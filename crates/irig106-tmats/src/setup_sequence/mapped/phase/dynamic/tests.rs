use super::super::tests::{
    IntervalView, Stream, TraceFact, check_real_intervals, frame, in_context, setup, time,
};
use super::*;
use crate::producer_delivery::{DeliveryError, DeliveryScope, ReadKind};
use crate::setup_layout::ExactSetupLayout;
use irig106_core::{BLOCK_BYTES, WholeEvent};
use std::io::Cursor;
use std::time::{Duration, Instant};
impl IntervalView for Producer<'_> {
    fn oracle_receipt(&self, id: usize, ordinal: usize) -> Option<&Entry<HostPayload>> {
        self.owners.candidate(id)?.mapped.receipts.get(ordinal)
    }
    fn oracle_pending(&self) -> Option<&super::super::super::summary::Summary> {
        self.pending_summary()
    }
}
fn root<'c>(a: usize, c: &'c SetupLayoutContext<'c>, b: &mut ManagedBudget) -> Producer<'c> {
    Producer::admit(
        a,
        c,
        SessionStart {
            label: Some("caller-labelled session start"),
        },
        b,
    )
    .unwrap()
}
fn controls() -> usize {
    // Independent named-layout inventory; do not call Producer::control_bytes.
    size_of::<Producer<'_>>() + ActiveIndex::control_bytes().unwrap() - size_of::<ActiveIndex>()
        + size_of::<ActivationReady<'_, '_>>()
        + size_of::<CoreTextPlan<'_, '_, HostPayload>>()
        + size_of::<ReadyCoreText<'_, '_, HostPayload>>()
        + size_of::<Seed<'_, '_, '_, '_>>()
        + size_of::<Stage<'_>>()
        + size_of::<IncomingGuard<'_>>()
        + size_of::<Input<'_, '_, '_>>()
        + size_of::<ObserveReady<'_>>()
        + size_of::<crate::paged_slots::Plan>()
        + size_of::<crate::active_index::Plan>()
}
fn inventory(p: &Producer<'_>) -> usize {
    let mut n = controls() + crate::paged_slots::tests::inventory(&p.owners)
        - size_of::<PagedSlots<Owner>>()
        + crate::active_index::tests::inventory(&p.index)
        - ActiveIndex::control_bytes().unwrap();
    let mut w = PageWork::default();
    for id in 0..p.owner_count() {
        let o = p.owners.get_counted(id, &mut w).unwrap();
        n += o.candidate.mapped.sequence.pairs.capacity() * size_of::<ProvenancedSetupFragment>();
        n += o.candidate.mapped.receipts.capacity() * size_of::<Entry<HostPayload>>();
        for pair in o.candidate.mapped.sequence.pairs() {
            n += pair.fragment().storage_inventory().text_capacity();
            n +=
                pair.provenance().fragment_capacity() * size_of::<crate::SetupProvenanceFragment>();
            n += pair.provenance().piece_capacity() * size_of::<crate::SetupProvenancePiece>();
        }
    }
    n
}
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    charged: usize,
    root: (crate::paged_slots::RootId, usize, usize, usize),
    index: String,
    controls: String,
    owners: Vec<String>,
}
fn snapshot(p: &Producer<'_>, b: &ManagedBudget) -> Snapshot {
    let mut w = PageWork::default();
    let owners = (0..p.owner_count())
        .map(|id| {
            let o = p.owners.get_counted(id, &mut w).unwrap();
            let m = &o.candidate.mapped;
            let pairs = m
                .sequence
                .pairs()
                .iter()
                .map(|pair| {
                    (
                        pair.fragment().text_bytes().as_ptr() as usize,
                        pair.fragment().text_bytes().to_vec(),
                        pair.fragment().storage_inventory().text_capacity(),
                        format!("{:?}", pair.provenance().fragments()),
                        format!("{:?}", pair.provenance().pieces()),
                    )
                })
                .collect::<Vec<_>>();
            format!(
                "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                m.state,
                o.candidate.phase,
                m.receipts
                    .iter()
                    .map(|e| (&e.receipt, &e.summary, &e.payload.0))
                    .collect::<Vec<_>>(),
                pairs,
                m.sequence.pairs.as_ptr(),
                m.receipts.as_ptr(),
                m.sequence.pairs.capacity(),
                m.receipts.capacity(),
                o.event,
                o.staged.is_some()
            )
        })
        .collect();
    Snapshot {
        charged: b.charged(),
        root: p.owners.identity(),
        index: crate::active_index::tests::snapshot_text(&p.index),
        controls: format!(
            "{:?} {:?} {:?} {:?} {:?} {} {} {} {}",
            p.prefix,
            p.recipient,
            p.terminal,
            p.incoming.candidate.is_some(),
            p.incoming.seed.is_some(),
            p.next_ordinal,
            p.last_end,
            p.maximum,
            p.delivery_attached
        ),
        owners,
    }
}
fn unknown() -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(3),
            input: Some(9),
            packet_ordinal: None,
            packet_offset: None,
        },
        fields: crate::SetupJoinFields {
            channel: None,
            data_type: None,
            sequence: None,
            format: None,
            rccver: None,
        },
        raw_csdw: None,
        text_span: None,
    }
}
fn expected_peak(p: &Producer<'_>, raw: &CoreSetupObservation<'_>) -> usize {
    // Literal independent capacities for ONE first fragment, CSDW removed once.
    let mut skip = 4;
    let mut pieces = 0;
    let data = raw.source().data_spans().collect::<Vec<_>>();
    for s in &data {
        let k = skip.min(s.len());
        skip -= k;
        pieces += usize::from(s.len() > k);
    }
    let text = raw.source().packet_facts().data_length() as usize - 4;
    let h = text
        + size_of::<crate::SetupProvenanceFragment>()
        + pieces * size_of::<crate::SetupProvenancePiece>()
        + size_of::<ProvenancedSetupFragment>()
        + size_of::<Entry<HostPayload>>();
    let t = data.len() * size_of::<&[u8]>() + pieces * size_of::<SetupSourcePiece>();
    let o = crate::paged_slots::tests::expected_plan::<Owner>(p.owner_count())
        - size_of::<PageReady<Owner>>();
    let i = crate::active_index::tests::planned(&p.index) - size_of::<IndexReady>();
    o + i + h + t
}
#[test]
fn numeric_inventory_is_fixed_and_prepaid() {
    assert_eq!(
        (
            PREFIX_CONTROLS,
            PREFIX_ROLES,
            RECENT_PER_OWNER,
            ROUTING_FANOUT
        ),
        (1, 32, 1, 16)
    );
    assert_eq!(Producer::control_bytes(), Some(controls()));
    assert!(size_of::<Incoming>() >= size_of::<Candidate>() + size_of::<State>());
    assert!(size_of::<Owner>() >= size_of::<Candidate>() + size_of::<Option<Plan>>());
    println!(
        "dynamic pointer_bits={} P=1 P_sources=32 Q<=A recent_per_owner=1 fanout=16 root={} incoming={} ready={} observe_ready={} owner={} controls={}",
        usize::BITS,
        size_of::<Producer<'_>>(),
        size_of::<Incoming>(),
        size_of::<ActivationReady<'_, '_>>(),
        size_of::<ObserveReady<'_>>(),
        size_of::<Owner>(),
        controls()
    );
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut b = ManagedBudget::new(controls() - 1);
        assert!(Producer::admit(4, ctx, SessionStart { label: None }, &mut b).is_err());
        assert_eq!(b.charged(), 0);
        b.try_set_limit(controls()).unwrap();
        let p = root(4, ctx, &mut b);
        assert_eq!(inventory(&p), b.charged());
        assert_eq!(p.managed_bytes(), Some(b.charged()));
        drop(p);
        assert_eq!(b.charged(), controls());
        b.try_release(controls()).unwrap();
    });
}
#[test]
fn real_source_activates_257_paged_owners_with_exact_peaks_and_bounded_work() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = vec![0xaa; 7];
        for n in 0..257 {
            let body = if n == 128 {
                vec![b'x'; BLOCK_BYTES + 5]
            } else if n % 3 == 0 {
                Vec::new()
            } else {
                b"A:b;".to_vec()
            };
            bytes.extend(setup(7, (n * 2) as u8, 1, &body));
        }
        let mut stream = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 28);
        let mut p = root(300, ctx, &mut b);
        let mut first = None;
        let mut model = crate::producer_index_design_tests::Model::with_limit(300);
        for n in 0..257 {
            stream.packet(|raw| {
                let peak=expected_peak(&p,raw);
                if matches!(n,0|16|256) {
                    let old=snapshot(&p,&b);let charged=b.charged();b.try_set_limit(charged+peak-1).unwrap();
                    assert!(matches!(p.activate_with(raw,&mut b,&mut Work::default(),Factories {panic:true,..Default::default()},|_,_|Ok(())),Err(PhaseError::Admission(AdmissionError::BudgetExhausted {phase:AdmissionPhase::Preflight,requested:Some(v),..})) if v==peak));
                    assert_eq!(snapshot(&p,&b),old);b.try_set_limit(1<<28).unwrap();
                }
                let before=b.charged();let mut w=Work::default();
                let event=p.dispatch(raw,&mut b,&mut w).unwrap().unwrap();assert_eq!(event.kind(),SetupStreamEventKind::Started);
                assert_eq!(p.owner_count(),n+1);assert_eq!(p.index.next_owner(),n+1);assert_eq!(p.index.active_count(),n+1);
                let expected=model.try_append().unwrap();assert_eq!(expected.owner,n);
                let actual=p.index.iter(&mut PageWork::default()).map(|r|{let k=r.unwrap();(k.slot(),k.owner())}).collect::<Vec<_>>();
                assert_eq!(actual,model.active().iter().map(|k|(k.slot,k.owner)).collect::<Vec<_>>());
                assert_eq!(b.charged(),inventory(&p));assert_eq!(p.managed_bytes(),Some(b.charged()));assert!(b.charged()>=before);
                let current=raw.source().packet_facts().data_length() as usize;
                assert!(w.total()<=64*(current+1+(300+PREFIX_CONTROLS+300+1)*(usize::BITS as usize/4+1)),"{}",w.total());
                let c=p.owners.candidate(0).unwrap();let ptr=c.mapped.sequence.pairs()[0].fragment().text_bytes().as_ptr();
                if n==0 {first=Some(ptr);}assert_eq!(first,Some(ptr));
                let owner=p.owners.get_counted(n,&mut PageWork::default()).unwrap();
                assert!(matches!(owner.cause,Cause::FirstObserved) == (n==0));
                assert!(p.incoming.candidate.is_none() && p.incoming.seed.is_none());
            });
        }
        drop(stream);
        let moved = p;
        assert!(moved.witness_packet_info(256, 0).is_some());
        let charge = b.charged();
        drop(moved);
        assert_eq!(b.charged(), charge);
        b.try_release(charge).unwrap();
    });
}
#[test]
fn every_staged_capacity_and_last_target_error_or_unwind_rolls_back_then_retries() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for scenario in 0..9 {
            let n = if scenario == 0 || scenario == 2 {
                0
            } else {
                16
            };
            let bytes = (0..=n)
                .flat_map(|i| setup(7, (i * 2) as u8, 1, b"A:b;"))
                .collect();
            let mut stream = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 28);
            let mut p = root(300, ctx, &mut b);
            for _ in 0..n {
                stream.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
            }
            stream.packet(|raw| {
                let peak = expected_peak(&p, raw);
                b.try_set_limit(b.charged() + peak).unwrap();
                let old = snapshot(&p, &b);
                let f = match scenario {
                    0 => Factories {
                        owner_leaf: 32,
                        ..Default::default()
                    },
                    1 => Factories {
                        owner_branch: 32,
                        ..Default::default()
                    },
                    2 => Factories {
                        index_leaf: 32,
                        ..Default::default()
                    },
                    3 => Factories {
                        index_branch: 32,
                        ..Default::default()
                    },
                    4 => Factories {
                        input_extra: 32,
                        ..Default::default()
                    },
                    5 => Factories {
                        pair_extra: 32,
                        ..Default::default()
                    },
                    6 => Factories {
                        receipt_extra: 32,
                        ..Default::default()
                    },
                    _ => Factories::default(),
                };
                if scenario < 7 {
                    assert!(matches!(
                        p.activate_with(raw, &mut b, &mut Work::default(), f, |_, _| Ok(())),
                        Err(PhaseError::Admission(AdmissionError::BudgetExhausted {
                            phase: AdmissionPhase::ActualCapacity,
                            ..
                        }))
                    ));
                } else if scenario == 7 {
                    assert!(
                        p.activate_with(raw, &mut b, &mut Work::default(), f, |id, _| {
                            if id == n - 1 {
                                Err(PhaseError::Inconsistent)
                            } else {
                                Ok(())
                            }
                        })
                        .is_err()
                    );
                } else {
                    assert!(
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.activate_with(
                            raw,
                            &mut b,
                            &mut Work::default(),
                            f,
                            |id, _| {
                                assert!(id != n - 1, "last target unwind");
                                Ok(())
                            }
                        )))
                        .is_err()
                    );
                }
                assert_eq!(snapshot(&p, &b), old);
                assert_eq!(p.owner_count(), n);
                assert_eq!(raw.observation().origin.packet_ordinal, Some(n as u64));
                b.try_set_limit(1 << 28).unwrap();
                p.dispatch(raw, &mut b, &mut Work::default()).unwrap();
                assert_eq!(p.owner_count(), n + 1);
                assert_eq!(b.charged(), inventory(&p));
            });
        }
    });
}

/// Interpretations: INT-045, INT-052
#[test]
fn prefix_sources_inherit_before_current_text_and_untrusted_initial_cannot_be_skipped() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let bytes = [
            frame(8, 0, 2, &[], false, false),
            setup(7, 10, 1, b"A:b;"),
            time(9, 0),
            setup(7, 12, 1, b"C:d;"),
        ]
        .concat();
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(4, ctx, &mut b);
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        assert_eq!(p.owner_count(), 0);
        assert!(p.prefix_state().has(Role::InitialOrderingViolation));
        assert!(p.prefix_packet_info(0).is_some());
        assert!(p.pending_summary().is_some());
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        assert!(p.state(0).unwrap().has(Role::InitialOrderingViolation));
        assert!(p.state(0).unwrap().has(Role::SourceInventoryUnavailable));
        assert!(matches!(
            p.owners.candidate(0).unwrap().phase.witnesses[0]
                .as_ref()
                .unwrap()
                .source,
            WitnessSource::Prefix(0)
        ));
        assert!(p.witness_packet_info(0, 0).is_some());
        let sum = p.summary(0, 0).unwrap();
        assert!(sum.pretext.is_some());
        assert_eq!(
            sum.data
                .ordinary(super::super::super::summary::OrdinaryClass::PreStart)
                .count(),
            Some(1)
        );
        assert_eq!(
            sum.data
                .ordinary(super::super::super::summary::OrdinaryClass::UnknownChannel)
                .count(),
            Some(1)
        );
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        assert!(p.state(0).unwrap().boundary().is_none());
        s.packet(|raw| {
            let old = snapshot(&p, &b);
            assert!(matches!(
                p.dispatch(raw, &mut b, &mut Work::default()),
                Err(PhaseError::UnavailableSeed)
            ));
            assert_eq!(snapshot(&p, &b), old);
        });
        assert_eq!(b.charged(), inventory(&p));
    });
    // No caller label is inferred from offset zero. A first text can be retained
    // with the initial-start finding; it cannot acquire initial authority.
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = Producer::admit(3, ctx, SessionStart { label: None }, &mut b).unwrap();
        let mut s = Stream::new([setup(7, 0, 1, b"A:b;"), time(9, 0)].concat(), true);
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        assert!(p.state(0).unwrap().has(Role::InitialStartUnavailable));
        assert!(p.state(0).unwrap().boundary().is_none());
    });
}

/// Interpretations: INT-011, INT-045, INT-046
#[test]
fn actual_new_owner_resolves_the_first_follower_and_hands_off_once() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let bytes = [
            time(9, 0),
            setup(7, 10, 1, b"A:b;"),
            time(9, 1),
            setup(7, 11, 1, b"A:b;"),
            frame(8, 0, 2, &[], false, false),
        ]
        .concat();
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(4, ctx, &mut b);
        for _ in 0..3 {
            s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        }
        assert!(p.state(0).unwrap().has(Role::UpdateSealBoundary));
        let old = p.state(0).unwrap().boundary().unwrap();
        p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        assert!(
            p.owners
                .candidate(0)
                .unwrap()
                .phase
                .recent
                .unwrap()
                .join
                .first_unavailable()
                .is_some()
        );
        s.packet(|raw| {
            let event = p
                .dispatch(raw, &mut b, &mut Work::default())
                .unwrap()
                .unwrap();
            assert_eq!(event.kind(), SetupStreamEventKind::Started);
            assert!(p.state(0).unwrap().has(Role::FirstContinuousFollower));
            assert_eq!(
                p.continuity_packet_info(0).unwrap().offset,
                raw.source().info().offset
            );
        });
        assert_eq!(p.owner_count(), 2);
        assert_eq!(p.state(0).unwrap().boundary(), Some(old));
        assert_eq!(p.sequence(0).unwrap().text_len(), 4);
        assert_eq!(p.sequence(1).unwrap().text_len(), 4);
        assert!(p.summary(0, 0).unwrap().interval_closed());
        assert!(!p.summary(1, 0).unwrap().interval_closed());
        let source = p.continuity_packet_info(0).unwrap().offset;
        let charge = b.charged();
        b.try_set_limit(charge).unwrap();
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        assert_eq!(b.charged(), charge);
        assert_eq!(
            p.summary(1, 0)
                .unwrap()
                .data
                .ordinary(super::super::super::summary::OrdinaryClass::OtherChannel)
                .count(),
            Some(1)
        );
        drop(s);
        let moved = p;
        assert_eq!(moved.continuity_packet_info(0).unwrap().offset, source);
        assert_eq!(b.charged(), inventory(&moved));
    });
}

#[test]
fn an_unproved_same_wire_binding_never_installs_role_31() {
    in_context(ExactSetupLayout::V24R1, |ctx_a| {
        in_context(ExactSetupLayout::V24R1, |ctx_b| {
            let mut s = Stream::new(
                [
                    time(9, 0),
                    setup(7, 10, 1, b"A:b;"),
                    time(9, 1),
                    setup(7, 11, 1, b"A:b;"),
                ]
                .concat(),
                true,
            );
            let mut b = ManagedBudget::new(1 << 24);
            let mut p = root(4, ctx_a, &mut b);
            for _ in 0..3 {
                s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
            }
            // cfg(test)-only private context substitution, not a supported operation.
            p.context = ctx_b;
            s.packet(|raw| {
            let packet=Packet::read(raw,ctx_b).unwrap();
            let c=p.owners.candidate(0).unwrap();
            let rec=c.phase.recent.unwrap();
            let forced=rec.join.preview_fragment(packet.observation,SetupJoinScope {same_reviewed_binding:Some(true),same_candidate_phase:Some(true)});
            assert_eq!(forced.event().kind(),SetupStreamEventKind::Joined);
            p.dispatch(raw,&mut b,&mut Work::default()).unwrap();
            assert!(!p.state(0).unwrap().has(Role::FirstContinuousFollower));
            assert!(matches!(p.owners.candidate(0).unwrap().phase.recent.unwrap().resolution,Some(Resolution::Packet {event,..}) if event.kind()==SetupStreamEventKind::Unavailable));
            assert_eq!(p.continuity_packet_info(0).unwrap().offset,raw.source().info().offset);
        });
        })
    });
}

#[test]
fn first_source_and_membership_are_not_owner_ids_or_freestanding_phase_labels() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut a = Stream::new(setup(7, 10, 1, b"A:b;"), true);
        let mut c = Stream::new(setup(7, 10, 1, b"A:b;"), true);
        let mut b = ManagedBudget::new(1 << 24);
        let p = root(2, ctx, &mut b);
        let other = root(2, ctx, &mut b);
        a.packet(|raw| {
            let packet = Packet::read(raw, ctx).unwrap();
            let cursor = p.check_source(raw).unwrap();
            let seed = Seed::derive(
                &p.prefix,
                &p.owners,
                &p.index,
                raw,
                &packet,
                cursor,
                &mut PageWork::default(),
            )
            .unwrap();
            assert!(seed.validate(&other.prefix, &packet, cursor).is_err());
            assert!(
                seed.validate(&p.prefix, &packet, (cursor.0 + 1, cursor.1))
                    .is_err()
            );
            c.packet(|foreign| {
                assert!(
                    seed.validate(&p.prefix, &Packet::read(foreign, ctx).unwrap(), cursor)
                        .is_err()
                )
            });
        });
    });
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut s = Stream::new(
            [setup(7, 10, 1, b"A:b;"), setup(7, 11, 1, b"C:d;")].concat(),
            true,
        );
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(3, ctx, &mut b);
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        s.packet(|raw| {
            let old = snapshot(&p, &b);
            assert!(matches!(
                p.dispatch(raw, &mut b, &mut Work::default()),
                Err(PhaseError::ExistingAppendUnavailable)
            ));
            assert_eq!(snapshot(&p, &b), old);
        });
    });
}

#[test]
#[allow(clippy::drop_non_drop)] // Explicitly end the exclusive delivery borrow.
fn real_delivery_guard_retries_the_identical_projection_or_blocks_until_abandonment() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for abandon in [false, true] {
            let mut s = Stream::new([setup(7, 10, 1, b"A:b;"), time(9, 0)].concat(), true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut p = root(3, ctx, &mut b);
            let scope_charge =
                DeliveryScope::<Cursor<Vec<u8>>, Producer<'_>>::control_bytes().unwrap();
            let mut scope = DeliveryScope::admit(
                &mut s.reader,
                &mut s.buf,
                &mut p,
                (Some(3), Some(9)),
                &mut b,
            )
            .unwrap();
            let access = scope.read_access().unwrap();
            assert_eq!(access.kind, ReadKind::Next);
            let actual = access
                .reader
                .next_packet_into(access.packet, Instant::now() + Duration::from_secs(10));
            assert!(matches!(actual, Ok(Some(WholeEvent::Packet))));
            let mut pending = scope.project(&actual).unwrap();
            let original = pending.actual() as *const _;
            let info = CorePacketSource::new(pending.packet()).unwrap().info() as *const _;
            let old = snapshot(pending.bank(), &b);
            let high = b.limit();
            b.try_set_limit(b.charged()).unwrap();
            for _ in 0..2 {
                assert!(matches!(
                    pending.try_dispatch(&mut b, &mut Work::default()),
                    Err(DeliveryError::Phase(PhaseError::Admission(
                        AdmissionError::BudgetExhausted {
                            phase: AdmissionPhase::Preflight,
                            ..
                        }
                    )))
                ));
                assert_eq!(snapshot(pending.bank(), &b), old);
                assert!(pending.events().is_none());
            }
            assert_eq!(pending.actual() as *const _, original);
            assert_eq!(
                CorePacketSource::new(pending.packet()).unwrap().info() as *const _,
                info
            );
            b.try_set_limit(high).unwrap();
            if abandon {
                drop(pending);
                assert!(matches!(
                    scope.read_access(),
                    Err(DeliveryError::UnfinishedDelivery)
                ));
                assert!(matches!(
                    scope.project(&actual),
                    Err(DeliveryError::UnfinishedDelivery)
                ));
                drop(scope);
                let charge = b.charged();
                assert!(matches!(
                    DeliveryScope::admit(
                        &mut s.reader,
                        &mut s.buf,
                        &mut p,
                        (Some(3), Some(9)),
                        &mut b
                    ),
                    Err(DeliveryError::Phase(PhaseError::SourceOrder))
                ));
                assert_eq!(b.charged(), charge); // no fresh clean-prefix reset
                continue;
            }
            assert!(
                pending
                    .try_dispatch(&mut b, &mut Work::default())
                    .unwrap()
                    .is_some()
            );
            assert_eq!(pending.bank().owner_count(), 1);
            assert_eq!(pending.bank().next_ordinal, 1);
            assert!(matches!(
                pending.try_dispatch(&mut b, &mut Work::default()),
                Err(DeliveryError::AlreadyAccepted)
            ));
            assert_eq!(pending.events().unwrap().count(), 1);
            assert_eq!(b.charged(), inventory(pending.bank()) + scope_charge);
            drop(pending);
            let access = scope.read_access().unwrap();
            let actual = access
                .reader
                .next_packet_into(access.packet, Instant::now() + Duration::from_secs(10));
            let mut pending = scope.project(&actual).unwrap();
            let charged = b.charged();
            b.try_set_limit(charged).unwrap();
            assert!(
                pending
                    .try_dispatch(&mut b, &mut Work::default())
                    .unwrap()
                    .is_none()
            );
            assert!(pending.bank().state(0).unwrap().boundary().is_some());
            assert_eq!(b.charged(), charged);
            drop(pending);
            let access = scope.read_access().unwrap();
            let actual = access
                .reader
                .next_packet_into(access.packet, Instant::now() + Duration::from_secs(10));
            let mut pending = scope.project(&actual).unwrap();
            pending.try_terminal(&mut b, &mut Work::default()).unwrap();
            assert!(pending.events().is_none());
            assert_eq!(b.charged(), charged);
        }
    });
}

pub(crate) fn overdrawn_observe_fixture(mut set: impl FnMut(&mut ManagedBudget, usize)) {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut s = Stream::new([setup(7, 10, 1, b"A:b;"), time(9, 0)].concat(), true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(2, ctx, &mut b);
        let mut scope = DeliveryScope::admit(
            &mut s.reader,
            &mut s.buf,
            &mut p,
            (Some(3), Some(9)),
            &mut b,
        )
        .unwrap();
        let access = scope.read_access().unwrap();
        let actual = access
            .reader
            .next_packet_into(access.packet, Instant::now() + Duration::from_secs(10));
        scope
            .project(&actual)
            .unwrap()
            .try_dispatch(&mut b, &mut Work::default())
            .unwrap();
        let access = scope.read_access().unwrap();
        let actual = access
            .reader
            .next_packet_into(access.packet, Instant::now() + Duration::from_secs(10));
        let mut pending = scope.project(&actual).unwrap();
        let old = snapshot(pending.bank(), &b);
        let charge = b.charged();
        assert!(b.try_set_limit(charge - 1).is_err());
        set(&mut b, charge - 1);
        for _ in 0..2 {
            assert!(matches!(
                pending.try_dispatch(&mut b, &mut Work::default()),
                Err(DeliveryError::Phase(PhaseError::Admission(
                    AdmissionError::BudgetExhausted {
                        phase: AdmissionPhase::Preflight,
                        requested: Some(0),
                        ..
                    }
                )))
            ));
            assert_eq!(snapshot(pending.bank(), &b), old);
            assert!(pending.events().is_none());
        }
        b.try_set_limit(charge).unwrap();
        pending.try_dispatch(&mut b, &mut Work::default()).unwrap();
        assert!(pending.bank().state(0).unwrap().boundary().is_some());
        assert_eq!(pending.bank().next_ordinal, 2);
        assert_eq!(b.charged(), charge);
    });
}

#[test]
fn current_work_is_independent_of_previous_text_and_no_text_flood_grows_nothing() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut totals = Vec::new();
        for len in [4, 400_000] {
            let body = vec![b'x'; len];
            let mut bytes = [
                time(9, 0),
                setup(7, 10, 1, &body),
                time(9, 1),
                setup(7, 11, 1, b"Z:v;"),
            ]
            .concat();
            for n in 0..1024 {
                bytes.extend(frame(
                    if n % 2 == 0 { 7 } else { 8 },
                    n as u8,
                    2,
                    &[],
                    false,
                    false,
                ));
            }
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut p = root(4, ctx, &mut b);
            for _ in 0..3 {
                s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
            }
            let mut work = Work::default();
            s.packet(|raw| p.dispatch(raw, &mut b, &mut work).unwrap());
            totals.push(work.total());
            let charge = b.charged();
            let shape = p.owners.identity();
            b.try_set_limit(charge).unwrap();
            for _ in 0..1024 {
                s.packet(|raw| {
                    p.dispatch(raw, &mut b, &mut Work::default()).unwrap();
                    assert_eq!(b.charged(), charge);
                    assert_eq!(p.owners.identity(), shape);
                });
            }
            assert_eq!(p.owner_count(), 2);
            assert_eq!(b.charged(), inventory(&p));
        }
        assert_eq!(totals[0], totals[1]);
    });
}

#[test]
fn dynamic_real_reader_traces_match_the_shared_offline_interval_oracle() {
    use crate::recipient_design_tests::Input as I;
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for len in 0..=3u32 {
            for encoded in 0..9usize.pow(len) {
                let mut n = encoded;
                let mut actions = Vec::new();
                for _ in 0..len {
                    let a = n % 9;
                    n /= 9;
                    actions.push(a);
                    if a == 6 {
                        break;
                    }
                }
                let mut bytes = if encoded % 2 == 1 {
                    vec![0xaa; 7]
                } else {
                    Vec::new()
                };
                let mut seq = [0u8; 2];
                for &a in &actions {
                    match a {
                        0 | 1 => bytes.extend(frame(7 + a as u16, 0, 2, &[], false, false)),
                        3 | 4 | 7 => {
                            let k = usize::from(a == 4);
                            seq[k] = seq[k].wrapping_add(2);
                            bytes.extend(setup(
                                7 + k as u16,
                                seq[k],
                                1,
                                if a == 4 { b"" } else { b"A:b;" },
                            ));
                        }
                        5 => bytes.extend(time(9, 0)),
                        _ => {}
                    }
                }
                let mut s = Stream::new(bytes, true);
                let mut b = ManagedBudget::new(1 << 24);
                let mut p = root(4, ctx, &mut b);
                let audit = recipient::audit::Guard::start(actions.len());
                let mut accepted = Vec::new();
                let mut facts = vec![None; actions.len()];
                for (id, &a) in actions.iter().enumerate() {
                    match a {
                        2 => {
                            let obs = unknown();
                            audit.event(id, obs.origin);
                            p.observe_unavailable_unknown(obs, &mut b, &mut Work::default())
                                .unwrap();
                            facts[id] = Some(TraceFact {
                                origin: obs.origin,
                                recovered: 0,
                            });
                            accepted.push((
                                id,
                                I::Packet {
                                    channel: None,
                                    text_owner: None,
                                    loss: true,
                                },
                            ));
                        }
                        6 => {
                            s.buf.clear();
                            let result = s.reader.next_packet_into(
                                &mut s.buf,
                                Instant::now() + Duration::from_secs(10),
                            );
                            let projected = s.ingress.observe(&s.reader, &s.buf, &result).unwrap();
                            assert!(matches!(projected, Observation::Terminal { .. }));
                            p.terminal(&projected, &mut b, &mut Work::default())
                                .unwrap();
                            accepted.push((id, I::Terminal));
                        }
                        8 => {
                            accepted.push((id, I::Pause));
                        }
                        _ => {
                            let mut success = false;
                            s.packet(|raw| {
                                let old = snapshot(&p, &b);
                                let owner_id = p.owner_count();
                                audit.event(id, raw.observation().origin);
                                if a == 7 {
                                    let high = b.limit();
                                    b.try_set_limit(b.charged()).unwrap();
                                    assert!(p.dispatch(raw, &mut b, &mut Work::default()).is_err());
                                    assert_eq!(snapshot(&p, &b), old);
                                    b.try_set_limit(high).unwrap();
                                }
                                match p.dispatch(raw, &mut b, &mut Work::default()) {
                                    Ok(event) => {
                                        facts[id] = Some(TraceFact {
                                            origin: raw.observation().origin,
                                            recovered: raw.source().info().recovered_bytes,
                                        });
                                        accepted.push((
                                            id,
                                            I::Packet {
                                                channel: Some(
                                                    raw.source().packet_facts().channel_id(),
                                                ),
                                                text_owner: event.map(|_| owner_id as u8),
                                                loss: raw.source().info().recovered_bytes != 0,
                                            },
                                        ));
                                        success = true;
                                    }
                                    Err(
                                        PhaseError::UnavailableSeed
                                        | PhaseError::UnavailableMembership
                                        | PhaseError::ExistingAppendUnavailable,
                                    ) => {
                                        assert_eq!(snapshot(&p, &b), old);
                                    }
                                    Err(e) => panic!("unexpected trace refusal: {e:?}"),
                                }
                            });
                            if !success {
                                break;
                            } // explicit private scope abandonment; no later read
                        }
                    }
                    assert_eq!(b.charged(), inventory(&p));
                    check_real_intervals(&p, &accepted, &facts, &audit);
                }
            }
        }
    });
}

#[test]
fn terminal_before_text_keeps_pending_and_full_index_refuses_without_a_new_owner() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(1, ctx, &mut b);
        let mut s = Stream::new(
            [setup(7, 10, 1, b"A:b;"), setup(7, 12, 1, b"C:d;")].concat(),
            true,
        );
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        s.packet(|raw| {
            let old = snapshot(&p, &b);
            assert!(matches!(
                p.activate_with(
                    raw,
                    &mut b,
                    &mut Work::default(),
                    Factories {
                        panic: true,
                        ..Default::default()
                    },
                    |_, _| Ok(())
                ),
                Err(PhaseError::Capacity)
            ));
            assert_eq!(snapshot(&p, &b), old);
            assert_eq!(p.index.slot_count(), 1);
        });
    });
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut s = Stream::new(vec![0xaa; 40], true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(1, ctx, &mut b);
        p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        let old = *p.pending_summary().unwrap();
        let charge = b.charged();
        b.try_set_limit(charge).unwrap();
        let actual = s
            .reader
            .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
        let projected = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
        p.terminal(&projected, &mut b, &mut Work::default())
            .unwrap();
        assert_eq!(p.owner_count(), 0);
        assert!(p.prefix_state().has(Role::SourceInventoryUnavailable));
        assert_eq!(*p.pending_summary().unwrap(), old);
        assert_eq!(b.charged(), charge);
        assert!(p.events().next().is_none());
        let actual = s
            .reader
            .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
        let projected = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
        let old = snapshot(&p, &b);
        p.terminal(&projected, &mut b, &mut Work::default())
            .unwrap();
        assert_eq!(snapshot(&p, &b), old);
    });
}

/// Interpretations: INT-045
#[test]
fn stream_opt_in_prefix_is_inherited_and_legacy_join_unknown_stays_pending() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        // Same deliberately non-conforming channel-7/8 oversized setup stress
        // placement as guide example 10, not a conforming CH.10 example.
        let large = vec![b'x'; BLOCK_BYTES + 4];
        let mut s = Stream::new(
            [
                setup(8, 10, 1, &large),
                setup(7, 10, 1, b"A:b;"),
                time(9, 0),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(3, ctx, &mut b);
        for _ in 0..3 {
            s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        }
        assert!(p.state(0).unwrap().has(Role::FirstSrccFramingWithheld));
        let second = p.state(1).unwrap();
        assert!(second.has(Role::FramingStreamOptIn));
        assert!(!second.has(Role::FirstSrccFramingWithheld));
        assert!(second.first.unwrap().supports_srcc);
        assert!(!second.has(Role::InitialFirstCandidateUntrusted));
        assert!(!second.has(Role::InitialSealBoundary));
        assert!(second.boundary().is_none());
        assert_eq!(b.charged(), inventory(&p));
    });
    in_context(ExactSetupLayout::V05, |ctx| {
        // Explicit historical layout premise; no conformance claim from these
        // synthetic modern-reader headers, and no guessed FRMT/version operand.
        let mut s = Stream::new(
            [setup(7, 10, 1, b"A:b;"), setup(7, 11, 1, b"C:d;")].concat(),
            true,
        );
        let mut b = ManagedBudget::new(1 << 24);
        let mut p = root(3, ctx, &mut b);
        s.packet(|raw| p.dispatch(raw, &mut b, &mut Work::default()).unwrap());
        assert_eq!(
            p.state(0).unwrap().first_srcc(),
            Some(RawField::NotDefinedByLayout)
        );
        assert!(p.state(0).unwrap().has(Role::FirstSrccUndefined));
        s.packet(|raw| {
            let old = snapshot(&p, &b);
            assert!(matches!(
                p.dispatch(raw, &mut b, &mut Work::default()),
                Err(PhaseError::UnavailableMembership)
            ));
            assert_eq!(snapshot(&p, &b), old);
        });
    });
}

/// Interpretations: INT-045
#[test]
fn routing_untrusted_first_candidate_blocks_new_channel_activation() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for later_trusted in [false, true] {
            // The cited time fixture's geometry/revision are supported. Only
            // DATA integrity fails; this is still the recognised FIRST marker.
            let bad = frame(9, 0, 0x11, &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0], true, false);
            let mut bytes = bad;
            if later_trusted {
                bytes.extend(time(9, 1));
            }
            bytes.extend(setup(7, 10, 1, b"A:b;"));
            let mut stream = Stream::new(bytes, true);
            let mut budget = ManagedBudget::new(1 << 24);
            let mut producer = root(4, ctx, &mut budget);
            let first = stream.packet(|raw| {
                let packet = Packet::read(raw, ctx).unwrap();
                assert!(!packet.marker_supported());
                let reading = packet.readings.marker.unwrap();
                assert!(matches!(reading.eligibility, Eligibility::Recognized(_)));
                assert!(matches!(reading.revision, Revision::Supported { .. }));
                assert!(matches!(reading.geometry, Geometry::Supported { .. }));
                assert_eq!(reading.data_checksum, CheckReading::Failed);
                producer
                    .dispatch(raw, &mut budget, &mut Work::default())
                    .unwrap();
                raw.observation().origin
            });
            if later_trusted {
                stream.packet(|raw| {
                    assert!(Packet::read(raw, ctx).unwrap().marker_supported());
                    producer
                        .dispatch(raw, &mut budget, &mut Work::default())
                        .unwrap();
                });
            }
            assert!(producer.prefix_state().has(Role::FirstTimeCandidate));
            assert!(
                producer
                    .prefix_state()
                    .has(Role::InitialFirstCandidateUntrusted)
            );
            assert_eq!(producer.prefix.first_time, Some(first));
            // There is NO existing owner: the other unsealed-initial guard
            // cannot be the reason this setup is refused.
            assert_eq!(producer.owner_count(), 0);
            assert_eq!(producer.index.active_count(), 0);
            stream.packet(|raw| {
                assert_eq!(raw.source().packet_facts().channel_id(), 7);
                let before = snapshot(&producer, &budget);
                for _ in 0..2 {
                    assert!(matches!(
                        producer.dispatch(raw, &mut budget, &mut Work::default()),
                        Err(PhaseError::UnavailableSeed)
                    ));
                    assert_eq!(snapshot(&producer, &budget), before);
                    assert_eq!(producer.owner_count(), 0);
                    assert!(producer.pending_summary().is_some());
                }
            });
            assert_eq!(budget.charged(), inventory(&producer));
        }
    });
}

/// Interpretations: INT-011, INT-045
#[test]
fn routing_newest_owner_controls_continuations_and_known_stop_evidence() {
    // Current-event slots intentionally advance on successful dispatch. This
    // snapshot checks the older owner's retained evidence, not that return slot.
    fn retained(producer: &Producer<'_>, id: usize) -> String {
        let candidate = producer.owners.candidate(id).unwrap();
        let mapped = &candidate.mapped;
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?}",
            candidate.phase,
            mapped.state,
            producer
                .owners
                .get_counted(id, &mut PageWork::default())
                .unwrap()
                .cause,
            mapped
                .receipts
                .iter()
                .map(|e| (&e.receipt, &e.summary, &e.payload.0))
                .collect::<Vec<_>>(),
            mapped
                .witnesses
                .iter()
                .flatten()
                .map(|w| (
                    &w.receipt.receipt,
                    &w.receipt.payload.0,
                    w.pair_count,
                    w.changed
                ))
                .collect::<Vec<_>>(),
            mapped
                .sequence
                .pairs()
                .iter()
                .map(|p| (
                    p.fragment().text_bytes().as_ptr(),
                    p.fragment().text_bytes()
                ))
                .collect::<Vec<_>>()
        )
    }
    in_context(ExactSetupLayout::V24R1, |ctx| {
        // Separate streams: a refused continuation MUST NOT be skipped to read
        // the stop case. Each final packet is the same original live delivery.
        for final_sequence in [12, 13] {
            let bytes = [
                time(9, 0),
                setup(7, 10, 1, b"A:b;"),
                time(9, 1),
                setup(7, 11, 1, b"C:d;"),
                setup(7, final_sequence, 1, b"E:f;"),
            ]
            .concat();
            let mut stream = Stream::new(bytes, true);
            let mut budget = ManagedBudget::new(1 << 24);
            let mut producer = root(4, ctx, &mut budget);
            for _ in 0..4 {
                stream.packet(|raw| {
                    producer
                        .dispatch(raw, &mut budget, &mut Work::default())
                        .unwrap()
                });
            }
            assert_eq!(producer.owner_count(), 2);
            assert!(producer.state(0).unwrap().boundary().is_some());
            assert!(producer.state(1).unwrap().boundary().is_none());
            assert_eq!(
                producer
                    .owners
                    .candidate(1)
                    .unwrap()
                    .mapped
                    .state
                    .last()
                    .unwrap()
                    .fields
                    .sequence,
                Some(11)
            );
            assert!(
                producer
                    .owners
                    .candidate(1)
                    .unwrap()
                    .mapped
                    .state
                    .first_stop()
                    .is_none()
            );
            let older = retained(&producer, 0);
            stream.packet(|raw| {
                let packet = Packet::read(raw, ctx).unwrap();
                let scope = SetupJoinScope {same_reviewed_binding: Some(true), same_candidate_phase: Some(true)};
                if final_sequence == 12 {
                    // +1 to the newest owner; the older sealed owner is NOT a
                    // valid reason to activate another run.
                    let before = snapshot(&producer, &budget);
                    assert_eq!(producer.owners.candidate(1).unwrap().mapped.state.preview_fragment(packet.observation, scope).event().kind(), SetupStreamEventKind::Joined);
                    assert!(matches!(producer.dispatch(raw, &mut budget, &mut Work::default()), Err(PhaseError::ExistingAppendUnavailable)));
                    assert_eq!(snapshot(&producer, &budget), before);
                    assert_eq!(producer.owner_count(), 2);
                } else {
                    // +2 is a known stop relative to owner 1, not owner 0.
                    let expected = producer.owners.candidate(1).unwrap().mapped.state.preview_fragment(packet.observation, scope).event();
                    assert_eq!(expected.kind(), SetupStreamEventKind::NotJoinable);
                    let event = producer.dispatch(raw, &mut budget, &mut Work::default()).unwrap().unwrap();
                    assert_eq!(event.kind(), SetupStreamEventKind::Started);
                    assert_eq!(producer.owner_count(), 3);
                    let newest = producer.owners.get_counted(2, &mut PageWork::default()).unwrap();
                    assert_eq!(newest.cause, Cause::KnownStop {owner: 1, first_stop: expected});
                    let stopped = producer.owners.candidate(1).unwrap();
                    assert_eq!(stopped.mapped.state.first_stop(), Some(expected));
                    let witness = stopped.mapped.witnesses.iter().flatten().find(|w| w.changed[0]).unwrap();
                    // N3/W13: fragment preview must retain NotJoinable AND the
                    // qualified scope, rather than an intervening Interrupted.
                    assert_eq!(witness.receipt.receipt.event, expected);
                    assert_eq!(witness.receipt.receipt.event.kind(), SetupStreamEventKind::NotJoinable);
                    assert_eq!(witness.receipt.receipt.scope, Some(scope));
                    assert_eq!(witness.receipt.receipt.event.observation(), packet.observation);
                    assert!(matches!(&witness.receipt.payload.0, CorePayload::Packet(p) if p.info().offset == raw.source().info().offset));
                    assert_eq!(producer.owners.get_counted(1, &mut PageWork::default()).unwrap().event, Some(expected));
                }
                assert_eq!(retained(&producer, 0), older);
                assert_eq!(budget.charged(), inventory(&producer));
            });
        }
    });
}
