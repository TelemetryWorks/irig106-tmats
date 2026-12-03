use super::super::tests::{
    IntervalView, Stream, TraceFact, check_real_intervals, frame, in_context, setup, time,
};
use super::*;
use crate::producer_delivery::{DeliveryError, DeliveryScope, ReadKind};
use crate::setup_layout::ExactSetupLayout;
use irig106_core::WholeEvent;
use std::{
    io::Cursor,
    time::{Duration, Instant},
};
fn root<'c>(a: usize, c: &'c SetupLayoutContext<'c>, b: &mut ManagedBudget) -> Producer<'c> {
    Producer::admit(
        c,
        SessionStart {
            label: Some("caller start"),
        },
        a,
        b,
    )
    .unwrap()
}
fn controls() -> usize {
    size_of::<Producer<'_>>() + ActiveIndex::control_bytes().unwrap() - size_of::<ActiveIndex>()
        + size_of::<Activation<'_, '_>>()
        + size_of::<retirement::LocatorPlan>()
        + size_of::<retirement::Transaction<'_, PagedSlots<Owner>>>()
        + size_of::<SplitLinks<'_, '_>>()
        + size_of::<strict::Plan<'_, '_>>()
        + size_of::<super::super::super::framed::FramePlan<'_, '_, '_, '_>>()
        + 3 * size_of::<Plan>()
        + size_of::<recipient::Change>()
        + size_of::<Input<'_, '_, '_>>()
        + size_of::<IncomingGuard<'_>>()
        + size_of::<Stage<'_>>()
        + size_of::<RestStage<'_, '_>>()
        + size_of::<crate::paged_slots::split::Split<'_, Owner>>()
        + size_of::<Before<'_, '_>>()
        + size_of::<After<'_, '_>>()
        + size_of::<strict::View<'_>>()
        + size_of::<BoundCoreEvidence<'_>>()
}
fn inventory(p: &Producer<'_>) -> usize {
    let mut n =
        controls() + p.catalog.independent_heap() + crate::paged_slots::tests::inventory(&p.owners)
            - std::mem::size_of_val(&p.owners)
            + crate::active_index::tests::inventory(&p.index)
            - ActiveIndex::control_bytes().unwrap();
    for i in 0..p.owner_count() {
        n += get(&p.owners, i).unwrap().mapped.independent_heap();
    }
    n
}
fn snapshot(p: &Producer<'_>, b: &ManagedBudget) -> String {
    format!(
        "{} {:?} {} {:?} {:?} {:?} {} {} {} {} {:?}",
        b.charged(),
        p.owners.identity(),
        crate::active_index::tests::snapshot_text(&p.index),
        (&p.prefix, p.catalog.snapshot()),
        p.recipient,
        p.terminal,
        p.next_ordinal,
        p.last_end,
        p.maximum,
        p.delivery_attached,
        (0..p.owner_count())
            .map(|i| {
                let o = get(&p.owners, i).unwrap();
                format!(
                    "{} {:?} {:?} {:?} {:?}",
                    o.mapped.snapshot(),
                    o.phase,
                    o.event,
                    o.cause,
                    (o.staged.is_some(), o.links)
                )
            })
            .collect::<Vec<_>>()
    )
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
impl IntervalView for Producer<'_> {
    fn oracle_receipt(&self, id: usize, n: usize) -> Option<&Entry<HostPayload>> {
        self.owners.entry(id, n)
    }
    fn oracle_pending(&self) -> Option<&super::super::super::summary::Summary> {
        self.pending_summary()
    }
}
// #277 loop ledger: <=29 link accesses for a changed entry, <=28 for
// an arm. One attributed Store access adds 1; radix <=L+1, split <=3L+3.
// Fixed locator selection/planning/validation/install contributes <=32+16new.
// NO active-owner or total-pending-Q term is permitted in this subtotal.
fn catalog_bound(changed: usize, armed: usize, fresh: bool) -> usize {
    let l = usize::BITS as usize / 4 + 1;
    32 + 16 * usize::from(fresh) + changed * (29 * (3 * l + 4) + 16) + armed * (28 * (l + 2) + 14)
}
fn dispatch(
    p: &mut Producer<'_>,
    r: &CoreSetupObservation<'_>,
    b: &mut ManagedBudget,
    m: usize,
    t: usize,
) -> Option<SetupStreamEvent> {
    let a = p.owner_count();
    let old_receipts = (0..a)
        .map(|i| get(&p.owners, i).unwrap().mapped.receipt_count())
        .sum::<usize>();
    // Independent source-state oracle OUTSIDE the counter window. No catalog
    // walk determines its own allowance, and no history enters this bound.
    let channel = r.source().packet_facts().channel_id();
    let changed = (0..a)
        .filter(|&id| {
            get(&p.owners, id).unwrap().phase.recent.is_some_and(|q| {
                q.resolution.is_none()
                    && get(&p.owners, id).unwrap().mapped.state().channel() == channel
            })
        })
        .count();
    let sealed_before = (0..a)
        .filter(|&id| get(&p.owners, id).unwrap().phase.seal.is_some())
        .count();
    let raw = crate::work_counter::raw_count();
    let pages = crate::work_counter::page_count();
    let catalog_before = crate::work_counter::catalog_count();
    let mut w = Work::default();
    let event = p.dispatch(r, b, &mut w).unwrap();
    // Return-side bookkeeping is part of the window, without collecting a Vec.
    assert_eq!(p.events().count(), p.owner_count());
    let raw = crate::work_counter::raw_count() - raw;
    let pages = crate::work_counter::page_count() - pages;
    let catalog_work = crate::work_counter::catalog_count() - catalog_before;
    let fresh = p.owner_count() > a;
    let text = event.is_some();
    let d = r.source().data_spans().count();
    let mut skip = 4;
    let pieces = r
        .source()
        .data_spans()
        .filter(|s| {
            let k = skip.min(s.len());
            skip -= k;
            s.len() > k
        })
        .count();
    assert!(
        raw <= raw_bound(m, d, pieces, a, 1, fresh),
        "raw={raw} bound={} old_receipts={old_receipts}",
        raw_bound(m, d, pieces, a, 1, fresh)
    );
    let armed = (0..p.owner_count())
        .filter(|&id| get(&p.owners, id).unwrap().phase.seal.is_some())
        .count()
        - sealed_before;
    let l = usize::BITS as usize / 4 + 1;
    // The source-plan pass over A is PHASE/index work, not catalog work.
    let catalog = catalog_bound(changed, armed, fresh);
    assert!(
        catalog_work <= catalog,
        "catalog_work={catalog_work} bound={catalog} changed={changed} armed={armed} fresh={fresh}"
    );
    assert!(
        pages <= page_bound(t, a, text, fresh) + (l + 1) * a + catalog,
        "pages={pages} old_receipts={old_receipts} changed={changed} armed={armed}"
    );
    let aux = w.targets + w.roles + w.validations + w.captures + w.publications;
    assert!(aux <= 20 * (a + 2), "phase work {aux}");
    event
}
#[test]
fn complete_named_controls_and_paged_backings_are_charged_once() {
    assert_eq!(Producer::control_bytes(), Some(controls()));
    let sizes = (
        size_of::<Producer<'_>>(),
        size_of::<Owner>(),
        size_of::<Payload>(),
        size_of::<strict::Ready<'_, '_>>(),
        size_of::<strict::Plan<'_, '_>>(),
        size_of::<Activation<'_, '_>>(),
        size_of::<crate::paged_slots::split::Split<'_, Owner>>(),
        controls(),
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        sizes,
        (46944, 29120, 8304, 12400, 1312, 29968, 1816, 102472)
    );
    #[cfg(target_pointer_width = "32")]
    assert_eq!(sizes, (33148, 20812, 6156, 4212, 888, 16496, 524, 67232));
    println!(
        "strict {}-bit root={} Owner={} Payload={} Ready={} Plan={} Activation={} Split={} controls={}",
        usize::BITS,
        size_of::<Producer<'_>>(),
        size_of::<Owner>(),
        size_of::<Payload>(),
        size_of::<strict::Ready<'_, '_>>(),
        size_of::<strict::Plan<'_, '_>>(),
        size_of::<Activation<'_, '_>>(),
        size_of::<crate::paged_slots::split::Split<'_, Owner>>(),
        controls()
    );
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut b = ManagedBudget::new(controls() - 1);
        assert!(Producer::admit(c, SessionStart { label: None }, 4, &mut b).is_err());
        assert_eq!(b.charged(), 0);
        b.try_set_limit(1 << 24).unwrap();
        let mut p = root(4, c, &mut b);
        assert_eq!(inventory(&p), b.charged());
        let mut s = Stream::new(
            [
                setup(7, 0, 1, b"A:b"),
                setup(7, 1, 1, b":c;"),
                setup(7, 2, 1, b""),
                setup(8, 0, 1, b"D:e;"),
            ]
            .concat(),
            true,
        );
        for (m, t) in [(3, 0), (3, 1), (0, 0), (4, 1)] {
            s.packet(|r| {
                dispatch(&mut p, r, &mut b, m, t);
            });
            assert_eq!(b.charged(), inventory(&p));
            assert_eq!(p.managed_bytes(), Some(b.charged()));
        }
        assert_eq!(p.owner_count(), 2);
        let o = get(&p.owners, 0).unwrap();
        assert_eq!(o.mapped.pair_count(), 3);
        assert_eq!(o.mapped.receipt_count(), 3);
        assert_eq!(o.mapped.frames().frame_count(), 1);
        assert_eq!(o.mapped.frames().extent(), 6);
        let mut w = PageWork::default();
        let actual = *o.mapped.frames().frame(0, &mut w).unwrap();
        assert_eq!(actual, crate::FramedRegions::new(b"A:b:c;").next().unwrap());
        assert!(p.summary(0, 0).unwrap().interval_closed());
        assert!(p.summary(0, 1).unwrap().interval_closed());
        assert!(p.summary(0, 2).unwrap().interval_closed());
        let charge = b.charged();
        drop(s);
        assert_eq!(
            get(&p.owners, 0)
                .unwrap()
                .mapped
                .pair(0)
                .unwrap()
                .fragment()
                .text_bytes(),
            b"A:b"
        );
        drop(p);
        assert_eq!(b.charged(), charge);
    });
}
#[test]
fn strict_tiny_appends_have_a_per_append_bound_independent_of_all_old_inventories() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for pattern in [
            b"".as_slice(),
            b"x".as_slice(),
            b":".as_slice(),
            b";".as_slice(),
            b"A:b;".as_slice(),
        ] {
            let n = 65_536usize;
            let bytes = (0..n).flat_map(|i| setup(7, i as u8, 1, pattern)).collect();
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(512 << 20);
            let mut p = root(1, c, &mut b);
            let mut first = None;
            for i in 0..n {
                s.packet(|r| {
                    dispatch(
                        &mut p,
                        r,
                        &mut b,
                        pattern.len(),
                        usize::from(pattern.contains(&b';')),
                    );
                });
                let o = get(&p.owners, 0).unwrap();
                let pair = o.mapped.pair(0).unwrap();
                let ptr = (
                    std::ptr::from_ref(pair),
                    pair.fragment().text_bytes().as_ptr(),
                    pair.provenance().pieces().as_ptr(),
                );
                if let Some(old) = first {
                    assert_eq!(ptr, old)
                } else {
                    first = Some(ptr)
                }
                assert_eq!(o.mapped.pair_count(), i + 1);
                assert_eq!(o.mapped.receipt_count(), i + 1);
            }
            assert_eq!(p.owner_count(), 1);
            assert_eq!(inventory(&p), b.charged());
            assert_eq!(p.managed_bytes(), Some(b.charged()));
        }
    });
}
#[test]
fn one_packet_installs_many_frame_roots_with_a_derived_byte_pass_bound() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let text = b"A:b;".repeat(16_385);
        let mut s = Stream::new(
            [setup(7, 0, 1, b"X:y;"), setup(7, 1, 1, &text)].concat(),
            true,
        );
        let mut b = ManagedBudget::new(1 << 26);
        let mut p = root(1, c, &mut b);
        s.packet(|r| {
            dispatch(&mut p, r, &mut b, 4, 1);
        });
        s.packet(|r| {
            dispatch(&mut p, r, &mut b, text.len(), 16_385);
        });
        let o = get(&p.owners, 0).unwrap();
        let mut w = PageWork::default();
        assert_eq!(o.mapped.frames().frame_count(), 16_386);
        let all = [b"X:y;".as_slice(), &text].concat();
        for (i, expected) in crate::FramedRegions::new(&all).enumerate() {
            assert_eq!(*o.mapped.frames().frame(i, &mut w).unwrap(), expected);
        }
        assert_eq!(b.charged(), inventory(&p));
    });
}

#[test]
fn strict_real_reader_traces_match_the_shared_offline_interval_oracle() {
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
fn no_text_and_unknown_floods_grow_no_pair_receipt_frame_or_owner_directory() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let n = 65_536;
        let mut bytes = setup(7, 0, 1, b"A:b;");
        bytes.extend(time(9, 0));
        for i in 0..n {
            bytes.extend(if i % 3 == 0 {
                time(9, i as u8)
            } else if i % 3 == 1 {
                setup(8, i as u8, 1, b"")
            } else {
                frame(10, i as u8, 2, &[], false, false)
            });
        }
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 25);
        let mut p = root(2, c, &mut b);
        for _ in 0..2 {
            s.packet(|r| {
                dispatch(&mut p, r, &mut b, 4, 1);
            });
        }
        // Only ordinary traffic and markers after setup: setup on a new channel
        // WOULD create a text owner (including empty text); this variant uses
        // the shared no-text preview explicitly, never reclassifies real text.
        let charge = b.charged();
        b.try_set_limit(charge).unwrap();
        let payload = get(&p.owners, 0).unwrap().mapped.storage_identity();
        for i in 0..n {
            s.packet(|r| {
                if i % 3 == 1 {
                    let packet = Packet::read(r, c).unwrap();
                    let cursor = p.check_source(r).unwrap();
                    let before = crate::work_counter::input_count();
                    let mut w = Work::default();
                    p.no_text(
                        Input::Packet(packet),
                        Some(cursor),
                        &mut b,
                        &mut w,
                        |_, _| Ok(()),
                    )
                    .unwrap();
                    w.inputs_since(before);
                    assert!(
                        w.total()
                            < page_bound(0, 1, false, false) + raw_bound(0, 1, 0, 1, 1, false) + 60
                    );
                } else {
                    dispatch(&mut p, r, &mut b, 0, 0);
                }
            });
            p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
                .unwrap();
            assert_eq!(b.charged(), charge);
            assert_eq!(p.owner_count(), 1);
        }
        // Witnesses/summary change, storage identities and pair/frame data do not.
        let o = get(&p.owners, 0).unwrap();
        assert_eq!(o.mapped.pair_count(), 1);
        assert_eq!(o.mapped.receipt_count(), 1);
        assert_eq!(o.mapped.frames().frame_count(), 1);
        assert_eq!(o.mapped.pair(0).unwrap().fragment().text_bytes(), b"A:b;");
        assert_eq!(payload, o.mapped.storage_identity());
        assert_eq!(inventory(&p), charge);
    });
}
#[test]
fn outer_owner_and_index_growth_preserve_original_maps_at_radix_boundaries() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut bytes = vec![0xaa; 7];
        for n in 0..257 {
            bytes.extend(setup(n as u16 + 1, 0, 1, b"A:b;"));
        }
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 28);
        let mut p = root(257, c, &mut b);
        let mut first = None;
        for i in 0..257 {
            s.packet(|r| {
                dispatch(&mut p, r, &mut b, 4, 1);
                let o = get(&p.owners, i).unwrap();
                let pair = o.mapped.pair(0).unwrap();
                assert_eq!(
                    pair.provenance().fragments()[0].observation(),
                    Packet::read(r, c).unwrap().observation
                );
                assert_eq!(pair.fragment().text_bytes(), b"A:b;");
                let origin = pair.provenance().fragments()[0].observation().origin;
                assert_eq!(origin.packet_offset, Some(r.source().info().offset));
            });
            let pair = get(&p.owners, 0).unwrap().mapped.pair(0).unwrap();
            let ptr = std::ptr::from_ref(pair);
            if let Some(old) = first {
                assert_eq!(old, ptr)
            } else {
                first = Some(ptr)
            }
            assert_eq!(inventory(&p), b.charged());
            assert_eq!(p.owners.len(), p.index.next_owner());
        }
    });
}
#[test]
fn append_and_activation_failures_and_unwind_roll_back_every_target_then_retry() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    in_context(ExactSetupLayout::V24R1, |c| {
        for fresh in [false, true] {
            let last = if fresh {
                setup(9, 0, 1, b"C:d;")
            } else {
                setup(7, 1, 1, b"C:d;")
            };
            let mut s = Stream::new(
                [setup(7, 0, 1, b"A:b;"), setup(8, 0, 1, b"E:f;"), last].concat(),
                true,
            );
            let mut b = ManagedBudget::new(1 << 26);
            let mut p = root(4, c, &mut b);
            for _ in 0..2 {
                s.packet(|r| {
                    dispatch(&mut p, r, &mut b, 4, 1);
                });
            }
            s.packet(|raw| {
                let high = b.limit();
                let old = snapshot(&p, &b);
                let info = raw.source().info() as *const _;
                b.try_set_limit(b.charged()).unwrap();
                {
                    let _tripwire = strict::fault::Guard::set(1);
                    assert!(p.dispatch(raw, &mut b, &mut Work::default()).is_err());
                }
                assert_eq!(old, snapshot(&p, &b));
                b.try_set_limit(high).unwrap();
                let attempt = |p: &mut Producer<'_>, b: &mut ManagedBudget, unwind: bool| {
                    let packet = Packet::read(raw, p.context).unwrap();
                    let cursor = p.check_source(raw).unwrap();
                    let mut w = Work::default();
                    let validate = |id: usize, _: &Plan| {
                        if id == 1 {
                            if unwind {
                                panic!("last old target")
                            } else {
                                return Err(PhaseError::Inconsistent);
                            }
                        }
                        Ok(())
                    };
                    if fresh {
                        p.activate(None, &packet, cursor, b, &mut w, validate)
                    } else {
                        let scope = joining_scope(&get(&p.owners, 0).unwrap().mapped, &packet);
                        p.append(0, scope, &packet, cursor, b, &mut w, validate)
                    }
                };
                assert!(attempt(&mut p, &mut b, false).is_err());
                assert_eq!(old, snapshot(&p, &b));
                assert!(catch_unwind(AssertUnwindSafe(|| attempt(&mut p, &mut b, true))).is_err());
                assert_eq!(old, snapshot(&p, &b));
                {
                    let _slack = strict::fault::Guard::set(2);
                    let exact = b.charged() + 65_536;
                    b.try_set_limit(exact).unwrap();
                    assert!(p.dispatch(raw, &mut b, &mut Work::default()).is_err());
                }
                assert_eq!(old, snapshot(&p, &b));
                b.try_set_limit(high).unwrap();
                dispatch(&mut p, raw, &mut b, 4, 1);
                assert_eq!(raw.source().info() as *const _, info);
                assert_eq!(inventory(&p), b.charged());
            });
        }
    });
}

#[test]
#[allow(clippy::drop_non_drop)] // Explicitly end the exclusive delivery borrow.
fn strict_real_delivery_guard_retries_the_identical_projection_or_blocks_until_abandonment() {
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

/// Interpretations: INT-011, INT-045, INT-046
#[test]
fn strict_actual_new_owner_resolves_the_first_follower_and_hands_off_once() {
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
        assert!(p.witness_packet_info(0, 0).is_some());
        let old = p.state(0).unwrap().boundary().unwrap();
        p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        assert!(
            get(&p.owners, 0)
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
        assert_eq!(get(&p.owners, 0).unwrap().mapped.text_len(), 4);
        assert_eq!(get(&p.owners, 1).unwrap().mapped.text_len(), 4);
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

fn batch_backing<T>(old: usize, n: usize) -> usize {
    fn nodes(n: usize) -> (usize, usize) {
        if n == 0 {
            return (0, 0);
        }
        let mut k = (n - 1) / 16 + 1;
        let leaves = k;
        let mut branches = 0;
        while k > 1 {
            k = (k - 1) / 16 + 1;
            branches += k;
        }
        (leaves, branches)
    }
    let (a, b) = nodes(old);
    let (c, d) = nodes(old + n);
    (c - a) * 16 * size_of::<T>() + (d - b) * 16 * crate::paged_slots::tests::node_size::<T>()
}
fn expected_peak(
    p: &Producer<'_>,
    raw: &CoreSetupObservation<'_>,
    current: Option<usize>,
    t: usize,
) -> usize {
    let data = raw.source().data_spans().collect::<Vec<_>>();
    let mut skip = 4;
    let mut pieces = 0;
    for span in &data {
        let k = skip.min(span.len());
        skip -= k;
        pieces += usize::from(span.len() > k);
    }
    let m = raw.source().packet_facts().data_length() as usize - 4;
    let count = current.map_or(0, |i| get(&p.owners, i).unwrap().mapped.pair_count());
    let frames = current.map_or(0, |i| {
        get(&p.owners, i).unwrap().mapped.frames().frame_count()
    });
    let payload = m
        + size_of::<crate::SetupProvenanceFragment>()
        + pieces * size_of::<crate::SetupProvenancePiece>();
    let temporary = size_of::<super::super::super::inputs::TemporaryInputs<'_>>()
        + data.len() * size_of::<&[u8]>()
        + pieces * size_of::<SetupSourcePiece>();
    let pair = crate::paged_slots::tests::expected_plan::<ProvenancedSetupFragment>(count)
        - size_of::<PageReady<ProvenancedSetupFragment>>();
    let receipt = crate::paged_slots::tests::expected_plan::<Entry<HostPayload>>(count)
        - size_of::<PageReady<Entry<HostPayload>>>();
    let frame = batch_backing::<crate::FramedRegion>(frames, t)
        + size_of::<super::super::super::framed::PreparedFrames<'_, '_, '_, '_, '_>>();
    let outer = if current.is_none() {
        crate::paged_slots::tests::expected_plan::<Owner>(p.owner_count())
            - size_of::<PageReady<Owner>>()
            + crate::active_index::tests::planned(&p.index)
            - size_of::<IndexReady>()
            + retirement::Catalog::expected_backing(
                raw.source().packet_facts().channel_id(),
                &(0..p.owner_count())
                    .map(|i| get(&p.owners, i).unwrap().mapped.state().channel())
                    .collect::<Vec<_>>(),
            )
    } else {
        0
    };
    payload + temporary + pair + receipt + frame + outer
}
#[test]
fn complete_peak_precedes_every_factory_at_payload_and_outer_page_boundaries() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for fresh in [false, true] {
            for old in [0, 1, 15, 16, 255, 256] {
                let mut bytes = Vec::new();
                for i in 0..old {
                    bytes.extend(setup(
                        if fresh { i as u16 + 1 } else { 7 },
                        i as u8,
                        1,
                        b"A:b;",
                    ));
                }
                bytes.extend(setup(
                    if fresh { old as u16 + 1 } else { 7 },
                    old as u8,
                    1,
                    b"C:d;",
                ));
                let mut s = Stream::new(bytes, true);
                let mut b = ManagedBudget::new(1 << 28);
                let mut p = root(257, c, &mut b);
                for _ in 0..old {
                    s.packet(|r| {
                        p.dispatch(r, &mut b, &mut Work::default()).unwrap();
                    });
                }
                s.packet(|raw|{
                let before=snapshot(&p,&b);let charge=b.charged();let peak=expected_peak(&p,raw,if fresh||old==0{None}else{Some(0)},1);
                b.try_set_limit(charge+peak-1).unwrap();
                {let _guard=strict::fault::Guard::set(1);
                    assert!(matches!(p.dispatch(raw,&mut b,&mut Work::default()),Err(PhaseError::Admission(AdmissionError::BudgetExhausted{phase:AdmissionPhase::Preflight,requested,..})) if requested==Some(peak)));
                }
                assert_eq!(before,snapshot(&p,&b));
                b.try_set_limit(charge+peak).unwrap();p.dispatch(raw,&mut b,&mut Work::default()).unwrap();
                assert_eq!(inventory(&p),b.charged());assert!(b.charged()<charge+peak,"transient control/input bytes must not be committed");
            });
            }
        }
    });
}
#[test]
fn strict_and_flat_share_copy_map_join_and_receipt_results_on_real_packet_seams() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for seed in 0usize..96 {
            let n = 1 + seed % 7;
            let mut bytes = Vec::new();
            let mut all = Vec::new();
            for i in 0..n {
                let text = if i % 3 == 0 {
                    b"A:b:c;".repeat(1 + seed * 17)
                } else if i % 3 == 1 {
                    Vec::new()
                } else {
                    b"BROKEN:tail".to_vec()
                };
                bytes.extend(setup(7, i as u8, 1, &text));
                all.extend(text);
            }
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 26);
            let mut flat_budget = ManagedBudget::new(1 << 26);
            let mut p = root(1, c, &mut b);
            let mut flat =
                MappedCandidate::<HostPayload>::admit_typed(7, &mut flat_budget).unwrap();
            for _ in 0..n {
                s.packet(|raw| {
                    let packet = Packet::read(raw, c).unwrap();
                    let scope = SetupJoinScope {
                        same_reviewed_binding: Some(true),
                        same_candidate_phase: Some(true),
                    };
                    let a = flat
                        .append_core_packet(
                            raw.source(),
                            packet.observation,
                            scope,
                            &mut flat_budget,
                        )
                        .unwrap();
                    let b = p
                        .dispatch(raw, &mut b, &mut Work::default())
                        .unwrap()
                        .unwrap();
                    assert_eq!(a, b);
                    let m = &get(&p.owners, 0).unwrap().mapped;
                    assert_eq!(m.state(), flat.state);
                    assert_eq!(m.pair_count(), flat.sequence.pairs.len());
                    for i in 0..m.pair_count() {
                        let pair = m.pair(i).unwrap();
                        let other = &flat.sequence.pairs[i];
                        assert_eq!(pair.fragment().text_bytes(), other.fragment().text_bytes());
                        assert_eq!(pair.fragment().csdw_bytes(), other.fragment().csdw_bytes());
                        assert_eq!(
                            pair.provenance().fragments(),
                            other.provenance().fragments()
                        );
                        assert_eq!(pair.provenance().pieces(), other.provenance().pieces());
                        assert_eq!(m.entry(i).unwrap().receipt, flat.receipts[i].receipt);
                        assert_eq!(
                            format!("{:?}", m.entry(i).unwrap().payload),
                            format!("{:?}", flat.receipts[i].payload)
                        );
                    }
                });
            }
            let m = &get(&p.owners, 0).unwrap().mapped;
            let mut pw = PageWork::default();
            let mut actual = (0..m.frames().frame_count())
                .map(|i| *m.frames().frame(i, &mut pw).unwrap())
                .collect::<Vec<_>>();
            actual.extend(m.frames().suffix());
            assert_eq!(actual, crate::FramedRegions::new(&all).collect::<Vec<_>>());
            assert_eq!(inventory(&p), b.charged());
        }
    });
}

#[test]
fn equal_incoming_work_does_not_depend_on_old_open_suffix_bytes() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut costs = Vec::new();
        for old in [4, 400_000] {
            let mut s = Stream::new(
                [setup(7, 0, 1, &vec![b'x'; old]), setup(7, 1, 1, b":c;")].concat(),
                true,
            );
            // This fixture needs a larger current-packet pool than Stream's
            // four-block default; retained text still survives after it drops.
            s.pool = irig106_core::BlockPool::new(32 * irig106_core::BLOCK_BYTES).unwrap();
            s.reader = irig106_core::WholePacketReader::stream(
                Cursor::new([setup(7, 0, 1, &vec![b'x'; old]), setup(7, 1, 1, b":c;")].concat()),
                irig106_core::WholePolicy::new().with_stream_opt_in(true),
                s.pool.clone(),
            )
            .unwrap();
            s.buf = irig106_core::PacketBuf::new(s.pool.clone()).unwrap();
            let mut b = ManagedBudget::new(1 << 25);
            let mut p = root(1, c, &mut b);
            s.packet(|r| {
                p.dispatch(r, &mut b, &mut Work::default()).unwrap();
            });
            s.packet(|r| {
                let raw = crate::work_counter::raw_count();
                let pages = crate::work_counter::page_count();
                dispatch(&mut p, r, &mut b, 3, 1);
                costs.push((
                    crate::work_counter::raw_count() - raw,
                    crate::work_counter::page_count() - pages,
                ));
            });
            assert_eq!(inventory(&p), b.charged());
        }
        assert_eq!(costs[0], costs[1]);
    });
}

#[test]
fn no_text_last_target_refusal_and_unwind_preserve_recipient_and_all_controls() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(
            [setup(7, 0, 1, b"A:b;"), setup(8, 0, 1, b"C:d;"), time(9, 0)].concat(),
            true,
        );
        let mut b = ManagedBudget::new(1 << 25);
        let mut p = root(3, c, &mut b);
        for _ in 0..2 {
            s.packet(|r| {
                p.dispatch(r, &mut b, &mut Work::default()).unwrap();
            });
        }
        b.try_set_limit(b.charged()).unwrap();
        s.packet(|raw| {
            let old = snapshot(&p, &b);
            for unwind in [false, true] {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    let packet = Packet::read(raw, c).unwrap();
                    let cursor = p.check_source(raw).unwrap();
                    p.no_text(
                        Input::Packet(packet),
                        Some(cursor),
                        &mut b,
                        &mut Work::default(),
                        |id, _| {
                            if id == 1 {
                                if unwind {
                                    panic!("last marker target")
                                } else {
                                    return Err(PhaseError::Inconsistent);
                                }
                            }
                            Ok(())
                        },
                    )
                }));
                assert!(if unwind {
                    result.is_err()
                } else {
                    result.unwrap().is_err()
                });
                assert_eq!(snapshot(&p, &b), old);
            }
            dispatch(&mut p, raw, &mut b, 0, 0);
            assert_eq!(inventory(&p), b.charged());
        });
    });
}

#[test]
fn two_owner_alternating_appends_stay_bounded_as_other_histories_grow() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let n = 3000usize;
        let bytes = (0..2 * n)
            .flat_map(|i| setup(7 + (i % 2) as u16, (i / 2) as u8, 1, b"A:b;"))
            .collect();
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(512 << 20);
        let mut p = root(2, c, &mut b);
        for _ in 0..2 * n {
            s.packet(|r| {
                dispatch(&mut p, r, &mut b, 4, 1);
            });
        }
        assert_eq!(p.owner_count(), 2);
        for id in 0..2 {
            let m = &get(&p.owners, id).unwrap().mapped;
            assert_eq!(m.receipt_count(), n);
            assert_eq!(m.pair_count(), n);
            assert_eq!(m.frames().frame_count(), n);
        }
        assert_eq!(inventory(&p), b.charged());
    });
}
#[test]
fn activation_after_two_owners_long_histories_stays_bounded() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let n = 4000usize;
        let mut bytes: Vec<u8> = (0..2 * n)
            .flat_map(|i| setup(7 + (i % 2) as u16, (i / 2) as u8, 1, b"A:b;"))
            .collect();
        bytes.extend(setup(9, 0, 1, b"C:d;"));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(512 << 20);
        let mut p = root(3, c, &mut b);
        for _ in 0..2 * n {
            s.packet(|r| {
                dispatch(&mut p, r, &mut b, 4, 1);
            });
        }
        assert_eq!(p.owner_count(), 2);
        for id in 0..2 {
            assert_eq!(get(&p.owners, id).unwrap().mapped.receipt_count(), n);
        }
        // The activation window includes BOTH already-long target histories.
        s.packet(|r| {
            dispatch(&mut p, r, &mut b, 4, 1);
        });
        assert_eq!(p.owner_count(), 3);
        let counts: Vec<_> = (0..3)
            .map(|id| get(&p.owners, id).unwrap().mapped.receipt_count())
            .collect();
        assert_eq!(counts, [n, n, 1]);
        for id in 0..2 {
            assert!(p.summary(id, n - 1).unwrap().interval_closed());
        }
        assert_eq!(inventory(&p), b.charged());
    });
}
#[test]
fn continuation_routes_to_the_newest_owner_on_the_same_channel() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let bytes = [
            setup(7, 0, 1, b"A:b;"),
            setup(7, 2, 1, b"C:d;"),
            setup(7, 3, 1, b"E:f;"),
            setup(7, 4, 1, b"G:h;"),
        ]
        .concat();
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 26);
        let mut p = root(4, c, &mut b);
        let mut counts = Vec::new();
        for _ in 0..4 {
            s.packet(|r| {
                dispatch(&mut p, r, &mut b, 4, 1);
            });
            counts.push(p.owner_count());
        }
        let receipts: Vec<_> = (0..p.owner_count())
            .map(|i| get(&p.owners, i).unwrap().mapped.receipt_count())
            .collect();
        assert_eq!(counts, vec![1, 2, 2, 2]);
        assert_eq!(receipts, vec![1, 3]);
        assert_eq!(
            get(&p.owners, 0)
                .unwrap()
                .mapped
                .pair(0)
                .unwrap()
                .fragment()
                .text_bytes(),
            b"A:b;"
        );
        let newest = &get(&p.owners, 1).unwrap().mapped;
        let text: Vec<_> = (0..newest.pair_count())
            .flat_map(|i| {
                newest
                    .pair(i)
                    .unwrap()
                    .fragment()
                    .text_bytes()
                    .iter()
                    .copied()
            })
            .collect();
        assert_eq!(text, b"C:d;E:f;G:h;");
        assert_eq!(inventory(&p), b.charged());
    });
}
#[test]
fn strict_final_ready_validation_refuses_extent_and_pending_tampering_before_commit() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for fresh in [false, true] {
            let last = if fresh {
                setup(9, 0, 1, b"G:h;")
            } else {
                setup(7, 1, 1, b"G:h;")
            };
            let mut s = Stream::new(
                [setup(7, 0, 1, b"A:b;"), setup(8, 0, 1, b"C:d;"), last].concat(),
                true,
            );
            let mut b = ManagedBudget::new(1 << 26);
            let mut p = root(4, c, &mut b);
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
            for _ in 0..2 {
                let access = scope.read_access().unwrap();
                let actual = access
                    .reader
                    .next_packet_into(access.packet, Instant::now() + Duration::from_secs(10));
                let mut pending = scope.project(&actual).unwrap();
                pending.try_dispatch(&mut b, &mut Work::default()).unwrap();
            }
            let access = scope.read_access().unwrap();
            assert_eq!(access.kind, ReadKind::Next);
            let actual = access
                .reader
                .next_packet_into(access.packet, Instant::now() + Duration::from_secs(10));
            assert!(matches!(actual, Ok(Some(WholeEvent::Packet))));
            let mut pending = scope.project(&actual).unwrap();
            let before = snapshot(pending.bank(), &b);
            let ledger = (b.limit(), b.charged());
            let result_ptr = pending.actual() as *const _;
            let info = CorePacketSource::new(pending.packet()).unwrap().info() as *const _;
            let ordinal = match pending.observation().unwrap() {
                Observation::Packet(raw) => raw.observation().origin.packet_ordinal.unwrap(),
                _ => panic!("expected actual pending packet"),
            };
            for mode in [3, 4] {
                for _ in 0..2 {
                    let guard = strict::fault::Guard::set(mode);
                    let result = pending.try_dispatch(&mut b, &mut Work::default());
                    drop(guard);
                    assert!(
                        matches!(
                            result,
                            Err(DeliveryError::Phase(PhaseError::Admission(
                                AdmissionError::InconsistentBuild
                            )))
                        ),
                        "fresh={fresh}, mode={mode}, result={result:?}"
                    );
                    assert_eq!(snapshot(pending.bank(), &b), before);
                    assert_eq!((b.limit(), b.charged()), ledger);
                    assert_eq!(inventory(pending.bank()) + scope_charge, b.charged());
                    assert!(pending.events().is_none());
                    assert_eq!(pending.actual() as *const _, result_ptr);
                    assert_eq!(
                        CorePacketSource::new(pending.packet()).unwrap().info() as *const _,
                        info
                    );
                    let Observation::Packet(raw) = pending.observation().unwrap() else {
                        panic!()
                    };
                    assert_eq!(raw.observation().origin.packet_ordinal, Some(ordinal));
                    // No reservation or exclusive budget borrow survives a
                    // refused reduction, even while this SAME Pending lives.
                    b.try_set_limit(ledger.1).unwrap();
                    b.try_set_limit(ledger.0).unwrap();
                }
            }
            pending.try_dispatch(&mut b, &mut Work::default()).unwrap();
            assert_eq!(pending.bank().owner_count(), if fresh { 3 } else { 2 });
            assert_eq!(pending.bank().next_ordinal, ordinal + 1);
            assert_eq!(
                get(&pending.bank().owners, if fresh { 2 } else { 0 })
                    .unwrap()
                    .mapped
                    .receipt_count(),
                if fresh { 1 } else { 2 }
            );
            assert_eq!(inventory(pending.bank()) + scope_charge, b.charged());
            let committed = snapshot(pending.bank(), &b);
            assert!(matches!(
                pending.try_dispatch(&mut b, &mut Work::default()),
                Err(DeliveryError::AlreadyAccepted)
            ));
            assert_eq!(snapshot(pending.bank(), &b), committed);
            assert_eq!(
                pending.events().unwrap().count(),
                pending.bank().owner_count()
            );
            assert_eq!(pending.actual() as *const _, result_ptr);
            assert_eq!(
                CorePacketSource::new(pending.packet()).unwrap().info() as *const _,
                info
            );
        }
    });
}

fn assert_reference(
    p: &Producer<'_>,
    reference: &super::reference::Producer<'_>,
    b: &ManagedBudget,
    rb: &ManagedBudget,
) {
    assert_eq!(p.canonical(), reference.canonical());
    assert_eq!(b.charged(), inventory(p));
    assert_eq!(rb.charged(), reference.independent_inventory());
    for kind in [
        retirement::Selection::Channel(7),
        retirement::Selection::Channel(8),
        retirement::Selection::Channel(9),
        retirement::Selection::Unknown,
        retirement::Selection::Terminal,
    ] {
        assert_eq!(
            p.catalog.selected(&p.owners, kind),
            reference.expected_q(kind)
        );
    }
    assert_eq!(
        p.catalog.pending(),
        reference.expected_q(retirement::Selection::Terminal).len()
    );
    assert!(p.catalog.pending() <= p.owner_count());
    assert!(p.owner_count() <= b.charged() / size_of::<Owner>());
}
#[test]
fn catalog_source_traces_preserve_the_frozen_nonretiring_producer_exactly() {
    in_context(ExactSetupLayout::V24R1, |c| {
        // All length-four traces over 8 real delivery/reduction actions. Nonempty
        // channel-8 text first refuses at zero headroom, then retries using
        // the SAME original ingress projection on each side. No normalize-all-
        // retired exclusion is permitted: retirement is disabled in this slice.
        for encoding in 0usize..8usize.pow(4) {
            let mut word = encoding;
            let mut actions = Vec::new();
            let mut bytes = Vec::new();
            for i in 0..4 {
                let a = word % 8;
                word /= 8;
                actions.push(a);
                if a == 7 {
                    break;
                }
                match a {
                    0 => bytes.extend(frame(7, i as u8, 2, &[], false, false)),
                    1 => bytes.extend(frame(8, i as u8, 2, &[], false, false)),
                    3 => bytes.extend(setup(7, i as u8, 1, if i % 2 == 0 { b"A:b;" } else { b"" })),
                    4 => bytes.extend(setup(8, i as u8, 1, b"C:d;")),
                    5 => bytes.extend(time(9, i as u8)),
                    _ => {}
                }
            }
            let mut source = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 27);
            let mut rb = ManagedBudget::new(1 << 27);
            let mut p = root(4, c, &mut b);
            let mut r = super::reference::Producer::admit(
                c,
                SessionStart {
                    label: Some("caller start"),
                },
                4,
                &mut rb,
            )
            .unwrap();
            for a in actions {
                match a {
                    2 => {
                        p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
                            .unwrap();
                        r.observe_unavailable_unknown(unknown(), &mut rb, &mut Work::default())
                            .unwrap();
                    }
                    6 => {
                        // Pause: neither source frontier nor recipient/Q changes.
                        let before = p.canonical();
                        assert_eq!(before, p.canonical());
                    }
                    7 => {
                        source.buf.clear();
                        let result = source.reader.next_packet_into(
                            &mut source.buf,
                            Instant::now() + Duration::from_secs(10),
                        );
                        let terminal = source
                            .ingress
                            .observe(&source.reader, &source.buf, &result)
                            .unwrap();
                        assert!(matches!(terminal, Observation::Terminal { .. }));
                        p.terminal(&terminal, &mut b, &mut Work::default()).unwrap();
                        r.terminal(&terminal, &mut rb, &mut Work::default())
                            .unwrap();
                        assert_reference(&p, &r, &b, &rb);
                        break;
                    }
                    _ => {
                        let mut accepted = false;
                        source.packet(|raw| {
                            if a == 4 {
                                b.try_set_limit(b.charged()).unwrap();
                                rb.try_set_limit(rb.charged()).unwrap();
                                let before = snapshot(&p, &b);
                                let old = r.canonical();
                                let rc = rb.charged();
                                let refused = p.dispatch(raw, &mut b, &mut Work::default());
                                let old_refused = r.dispatch(raw, &mut rb, &mut Work::default());
                                assert!(refused.is_err());
                                match (&refused, &old_refused) {
                                    (
                                        Err(PhaseError::Admission(_)),
                                        Err(PhaseError::Admission(_)),
                                    ) => (),
                                    _ => assert_eq!(
                                        format!("{refused:?}"),
                                        format!("{old_refused:?}")
                                    ),
                                }
                                assert_eq!(before, snapshot(&p, &b));
                                assert_eq!(old, r.canonical());
                                assert_eq!(rc, rb.charged());
                                b.try_set_limit(1 << 27).unwrap();
                                rb.try_set_limit(1 << 27).unwrap();
                            }
                            let result = p.dispatch(raw, &mut b, &mut Work::default());
                            let old_result = r.dispatch(raw, &mut rb, &mut Work::default());
                            assert_eq!(format!("{result:?}"), format!("{old_result:?}"));
                            accepted = result.is_ok();
                        });
                        assert_reference(&p, &r, &b, &rb);
                        if !accepted {
                            break;
                        }
                    }
                }
                assert_reference(&p, &r, &b, &rb);
            }
            // Observe actual source EOF only when the trace consumed all bytes.
            // A terminal action is last; it does not stand in for pause/refusal.
        }
    });
}

#[test]
fn catalog_real_seals_resolve_only_preexisting_links_and_unknown_marks_once() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(
            [
                setup(7, 0, 1, b"A:b;"),
                setup(7, 2, 1, b"C:d;"),
                time(9, 0),
                frame(8, 0, 2, &[], false, false),
                setup(7, 3, 1, b"E:f;"),
                time(7, 4),
                time(7, 5),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(1 << 27);
        let mut p = root(4, c, &mut b);
        for _ in 0..2 {
            s.packet(|raw| {
                dispatch(&mut p, raw, &mut b, 4, 1);
            });
        }
        let charge = b.charged();
        b.try_set_limit(charge).unwrap();
        s.packet(|raw| {
            dispatch(&mut p, raw, &mut b, 0, 0);
        });
        assert_eq!(
            p.catalog
                .selected(&p.owners, retirement::Selection::Terminal),
            [0, 1]
        );
        assert_eq!(
            p.catalog
                .selected(&p.owners, retirement::Selection::Unknown),
            [0, 1]
        );
        let before_catalog = p.catalog.snapshot();
        s.packet(|raw| {
            dispatch(&mut p, raw, &mut b, 0, 0);
        });
        assert_eq!(p.catalog.snapshot(), before_catalog);
        p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        assert!(
            p.catalog
                .selected(&p.owners, retirement::Selection::Unknown)
                .is_empty()
        );
        assert_eq!(p.catalog.pending(), 2);
        let once = p.catalog.snapshot();
        for _ in 0..1024 {
            p.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
                .unwrap();
            assert_eq!(p.catalog.snapshot(), once);
        }
        assert_eq!(b.charged(), charge);
        b.try_set_limit(1 << 27).unwrap();
        s.packet(|raw| {
            dispatch(&mut p, raw, &mut b, 4, 1);
        });
        assert_eq!(p.owner_count(), 3);
        assert_eq!(p.catalog.newest(7).unwrap(), Some(2));
        assert_eq!(p.catalog.pending(), 0);
        assert!(p.state(1).unwrap().has(Role::FirstContinuousFollower));
        assert!(!p.state(0).unwrap().has(Role::FirstContinuousFollower));
        for id in [0, 1] {
            assert!(
                get(&p.owners, id)
                    .unwrap()
                    .phase
                    .recent
                    .unwrap()
                    .resolution
                    .is_some()
            );
        }
        b.try_set_limit(b.charged()).unwrap();
        // The same-channel marker seals owner 2 but must NOT resolve its NEW
        // link: its changed run was selected before the arms were published.
        s.packet(|raw| {
            dispatch(&mut p, raw, &mut b, 0, 0);
        });
        assert_eq!(
            p.catalog
                .selected(&p.owners, retirement::Selection::Channel(7)),
            [2]
        );
        s.packet(|raw| {
            dispatch(&mut p, raw, &mut b, 0, 0);
        });
        assert_eq!(p.catalog.pending(), 0);
        assert_eq!(b.charged(), inventory(&p));
    });
}

#[test]
fn catalog_aggregate_final_refusal_and_unwind_keep_the_same_delivery_retryable() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    in_context(ExactSetupLayout::V24R1, |c| {
        // Existing append, new-channel activation, and multi-owner marker arms.
        for last in [setup(7, 1, 1, b"E:f;"), setup(9, 0, 1, b"E:f;"), time(9, 0)] {
            let mut s = Stream::new(
                [setup(7, 0, 1, b"A:b;"), setup(8, 0, 1, b"C:d;"), last].concat(),
                true,
            );
            let mut b = ManagedBudget::new(1 << 27);
            let mut p = root(4, c, &mut b);
            let sc = DeliveryScope::<Cursor<Vec<u8>>, Producer<'_>>::control_bytes().unwrap();
            let mut scope = DeliveryScope::admit(
                &mut s.reader,
                &mut s.buf,
                &mut p,
                (Some(3), Some(9)),
                &mut b,
            )
            .unwrap();
            for _ in 0..2 {
                let a = scope.read_access().unwrap();
                let result = a
                    .reader
                    .next_packet_into(a.packet, Instant::now() + Duration::from_secs(10));
                scope
                    .project(&result)
                    .unwrap()
                    .try_dispatch(&mut b, &mut Work::default())
                    .unwrap();
            }
            let a = scope.read_access().unwrap();
            let result = a
                .reader
                .next_packet_into(a.packet, Instant::now() + Duration::from_secs(10));
            let mut pending = scope.project(&result).unwrap();
            let before = snapshot(pending.bank(), &b);
            let ledger = (b.limit(), b.charged());
            let info = CorePacketSource::new(pending.packet()).unwrap().info() as *const _;
            let ordinal = match pending.observation().unwrap() {
                Observation::Packet(raw) => raw.observation().origin.packet_ordinal.unwrap(),
                _ => panic!("packet required"),
            };
            for mode in [1, 2] {
                let g = retirement::fault::Guard::set(mode);
                if mode == 1 {
                    assert!(pending.try_dispatch(&mut b, &mut Work::default()).is_err());
                } else {
                    assert!(
                        catch_unwind(AssertUnwindSafe(
                            || pending.try_dispatch(&mut b, &mut Work::default())
                        ))
                        .is_err()
                    );
                }
                drop(g);
                assert_eq!(snapshot(pending.bank(), &b), before);
                assert_eq!((b.limit(), b.charged()), ledger);
                assert_eq!(inventory(pending.bank()) + sc, b.charged());
                assert!(pending.events().is_none());
                assert_eq!(
                    CorePacketSource::new(pending.packet()).unwrap().info() as *const _,
                    info
                );
                b.try_set_limit(ledger.1).unwrap();
                b.try_set_limit(ledger.0).unwrap();
            }
            pending.try_dispatch(&mut b, &mut Work::default()).unwrap();
            assert_eq!(pending.bank().next_ordinal, ordinal + 1);
            assert_eq!(inventory(pending.bank()) + sc, b.charged());
            assert!(matches!(
                pending.try_dispatch(&mut b, &mut Work::default()),
                Err(DeliveryError::AlreadyAccepted)
            ));
        }
    });
}

#[test]
fn catalog_locator_slack_is_in_the_live_text_peak_then_explicit_retry_succeeds() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(setup(0x1234, 0, 1, b"A:b;"), true);
        let mut b = ManagedBudget::new(1 << 27);
        let mut p = root(1, c, &mut b);
        s.packet(|raw| {
            let peak = expected_peak(&p, raw, None, 1);
            b.try_set_limit(b.charged() + peak).unwrap();
            let before = snapshot(&p, &b);
            let guard = retirement::fault::Guard::set(3);
            assert!(matches!(
                p.dispatch(raw, &mut b, &mut Work::default()),
                Err(PhaseError::Admission(AdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::ActualCapacity,
                    ..
                }))
            ));
            drop(guard);
            assert_eq!(snapshot(&p, &b), before);
            assert_eq!(b.charged(), inventory(&p));
            dispatch(&mut p, raw, &mut b, 4, 1);
            assert_eq!(b.charged(), inventory(&p));
        });
    });
}

// Independent phase-relation oracle, outside the catalog counter window.
// The catalog cannot enlarge its own allowance by selecting a longer run.
fn checked_catalog_delivery<T>(
    p: &mut Producer<'_>,
    b: &mut ManagedBudget,
    selection: retirement::Selection,
    operation: impl FnOnce(&mut Producer<'_>, &mut ManagedBudget) -> T,
) -> (T, usize) {
    let old_n = p.owner_count();
    let changed = (0..old_n)
        .filter(|&id| {
            let Some(q) = get(&p.owners, id).unwrap().phase.recent else {
                return false;
            };
            q.resolution.is_none()
                && match selection {
                    retirement::Selection::Channel(c) => q.join.channel() == c,
                    retirement::Selection::Unknown => q.join.first_unavailable().is_none(),
                    retirement::Selection::Terminal => true,
                }
        })
        .count();
    let sealed_before = (0..old_n)
        .filter(|&id| get(&p.owners, id).unwrap().phase.seal.is_some())
        .count();
    let before = crate::work_counter::catalog_count();
    let result = operation(p, b);
    let measured = crate::work_counter::catalog_count() - before;
    let armed = (0..p.owner_count())
        .filter(|&id| get(&p.owners, id).unwrap().phase.seal.is_some())
        .count()
        - sealed_before;
    let bound = catalog_bound(changed, armed, p.owner_count() > old_n);
    assert!(
        measured <= bound,
        "catalog_work={measured} bound={bound} r={changed} k={armed} selection={selection:?}"
    );
    assert!(
        measured >= changed + armed,
        "real catalog visits must be counted"
    );
    (result, measured)
}

#[test]
fn catalog_attributed_work_is_q_independent_across_real_producer_paths() {
    use retirement::Selection::{Channel, Terminal as All, Unknown};
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut zero_samples = None;
        for q in [256usize, 512] {
            let deliveries = 3000usize;
            let mut bytes: Vec<_> = (0..q)
                .flat_map(|i| setup(i as u16, 0, 1, b"A:b;"))
                .collect();
            bytes.extend(time(0xfffd, 0));
            for i in 0..deliveries {
                bytes.extend(frame(0xfffe, i as u8, 2, &[], false, false));
            }
            bytes.extend(setup(0xfffc, 0, 1, b"C:d;"));
            bytes.extend(setup(0xfffc, 1, 1, b"E:f;"));
            bytes.extend(time(0xfffd, 1));
            bytes.extend(frame(0xfffe, 0, 2, &[], false, false));
            bytes.extend(frame(0, 1, 2, &[], false, false));
            bytes.extend(frame(0, 2, 2, &[], false, false));
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(512 << 20);
            let mut p = root(q + 2, c, &mut b);
            for _ in 0..q {
                s.packet(|raw| {
                    dispatch(&mut p, raw, &mut b, 4, 1);
                });
            }
            b.try_set_limit(b.charged()).unwrap();
            s.packet(|raw| {
                dispatch(&mut p, raw, &mut b, 0, 0);
            });
            assert_eq!(p.catalog.pending(), q);
            let charge = b.charged();
            let identity = p.owners.identity();
            let mut ordinary_zero = None;
            let mut unknown_zero = None;
            for i in 0..deliveries {
                // Immediately after the heavy seal/first unknown, zero-change
                // deliveries get the SAME constant budget, never deferred work.
                s.packet(|raw| {
                    let (_, work) =
                        checked_catalog_delivery(&mut p, &mut b, Channel(0xfffe), |p, b| {
                            dispatch(p, raw, b, 0, 0)
                        });
                    assert_eq!(*ordinary_zero.get_or_insert(work), work);
                });
                let (_, work) = checked_catalog_delivery(&mut p, &mut b, Unknown, |p, b| {
                    p.observe_unavailable_unknown(unknown(), b, &mut Work::default())
                        .unwrap();
                });
                if i == 0 {
                    assert!(work >= q);
                } else {
                    assert_eq!(*unknown_zero.get_or_insert(work), work);
                }
                assert_eq!(p.catalog.pending(), q);
                assert_eq!(b.charged(), charge);
            }
            assert_eq!(p.owners.identity(), identity);
            assert_eq!(b.charged(), inventory(&p));
            // With Q still large and static, activation AND append each get
            // r=0/k=0. A walk of old links cannot hide inside phase's A scans.
            b.try_set_limit(512 << 20).unwrap();
            s.packet(|raw| {
                dispatch(&mut p, raw, &mut b, 4, 1);
            });
            s.packet(|raw| {
                dispatch(&mut p, raw, &mut b, 4, 1);
            });
            assert_eq!(p.owner_count(), q + 1);
            assert_eq!(get(&p.owners, q).unwrap().mapped.receipt_count(), 2);
            assert_eq!(p.catalog.pending(), q);
            b.try_set_limit(b.charged()).unwrap();
            let charge = b.charged();
            // Arm a SMALL fresh batch among many already uncertain links.
            s.packet(|raw| {
                dispatch(&mut p, raw, &mut b, 0, 0);
            });
            assert_eq!(p.catalog.pending(), q + 1);
            let mut post_arm_zero = 0;
            s.packet(|raw| {
                (_, post_arm_zero) =
                    checked_catalog_delivery(&mut p, &mut b, Channel(0xfffe), |p, b| {
                        dispatch(p, raw, b, 0, 0)
                    });
            });
            checked_catalog_delivery(&mut p, &mut b, Unknown, |p, b| {
                p.observe_unavailable_unknown(unknown(), b, &mut Work::default())
                    .unwrap();
            });
            let (_, repeated_unknown) =
                checked_catalog_delivery(&mut p, &mut b, Unknown, |p, b| {
                    p.observe_unavailable_unknown(unknown(), b, &mut Work::default())
                        .unwrap();
                });
            assert_eq!(Some(repeated_unknown), unknown_zero);
            // A readable channel resolves ONLY that channel's one link.
            s.packet(|raw| {
                dispatch(&mut p, raw, &mut b, 0, 0);
            });
            assert_eq!(p.catalog.pending(), q);
            let mut channel_zero = 0;
            s.packet(|raw| {
                (_, channel_zero) = checked_catalog_delivery(&mut p, &mut b, Channel(0), |p, b| {
                    dispatch(p, raw, b, 0, 0)
                });
            });
            assert_eq!(p.catalog.pending(), q);
            // Real terminal closes the remaining links once; actual fused EOF
            // immediately afterwards must do zero catalog work.
            s.buf.clear();
            let actual = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
            let terminal = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
            assert!(matches!(terminal, Observation::Terminal { .. }));
            checked_catalog_delivery(&mut p, &mut b, All, |p, b| {
                p.terminal(&terminal, b, &mut Work::default()).unwrap()
            });
            assert_eq!(p.catalog.pending(), 0);
            s.buf.clear();
            let actual = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
            let fused = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
            assert!(matches!(fused, Observation::Fused(_)));
            let (_, fused_zero) = checked_catalog_delivery(&mut p, &mut b, All, |p, b| {
                p.terminal(&fused, b, &mut Work::default()).unwrap()
            });
            assert_eq!(fused_zero, 0);
            assert_eq!(b.charged(), charge);
            assert_eq!(b.charged(), inventory(&p));
            let samples = (
                ordinary_zero.unwrap(),
                unknown_zero.unwrap(),
                post_arm_zero,
                channel_zero,
                fused_zero,
            );
            assert_eq!(
                *zero_samples.get_or_insert(samples),
                samples,
                "zero-change work must be identical at q=256 and q=512"
            );
            println!("catalog static q={q}, 3000 ordinary + 3000 unknown: zero-change {samples:?}");
        }
    });
}
