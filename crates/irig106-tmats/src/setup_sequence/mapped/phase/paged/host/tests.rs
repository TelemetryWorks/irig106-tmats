use super::super::super::tests::{Stream, setup};
use super::*;
#[test]
fn cached_premise_binding_work_is_constant_in_caller_premise_count() {
    fn run(n: usize) -> usize {
        let ps: Vec<_> = (0..n)
            .map(|_| Premise::supported(PacketLayout::V24R1, None, "same physical premise"))
            .collect();
        let c = Context::explicit(&ps);
        let mut b = ManagedBudget::new(16 << 20);
        let before = crate::work_counter::raw_count();
        let mut h = Host::admit(&c, None, 2, &mut b).unwrap();
        let resolution = crate::work_counter::raw_count() - before;
        assert_eq!(resolution, 2 * n - 1);
        let mut stream = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut cost = 0;
        stream.packet(|raw| {
            let before = crate::work_counter::raw_count();
            h.inner.dispatch(raw, &mut b, &mut Work::default()).unwrap();
            for change in h.changes() {
                for e in change.record().evidence() {
                    for r in e.readings() {
                        let _ = r.status();
                    }
                }
            }
            cost = crate::work_counter::raw_count() - before;
        });
        assert_eq!(h.managed_bytes(), Some(b.charged()));
        cost
    }
    assert_eq!(run(1), run(1024), "premise rescan mutant must fail here");
    for premises in [
        vec![],
        vec![Premise::unsupported(88, None, "opaque")],
        vec![
            Premise::supported(PacketLayout::V24R1, None, "a"),
            Premise::supported(PacketLayout::V22, None, "b"),
        ],
    ] {
        let c = Context::explicit(&premises);
        let mut b = ManagedBudget::new(16 << 20);
        let _h = Host::admit(&c, None, 1, &mut b).unwrap();
        let before = crate::work_counter::raw_count();
        for _ in 0..100 {
            assert!(c.select().is_err());
        }
        assert_eq!(
            crate::work_counter::raw_count(),
            before,
            "negative premise resolution must be cached too"
        );
    }
}
#[test]
fn public_fixed_controls_are_accounted_once_in_the_independent_private_inventory() {
    let ps = [Premise::supported(PacketLayout::V24R1, None, "inventory")];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    let mut h = Host::admit(&c, None, 2, &mut b).unwrap();
    let extra = extra_controls().unwrap();
    #[cfg(target_pointer_width = "64")]
    assert_eq!(extra, 9520);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(extra, 5724);
    assert_eq!(
        super::super::tests::inventory(&h.inner) + extra,
        b.charged()
    );
    let mut stream = Stream::new(setup(7, 0, 1, b"A:b;"), true);
    stream.packet(|raw| {
        h.inner.dispatch(raw, &mut b, &mut Work::default()).unwrap();
    });
    assert_eq!(
        super::super::tests::inventory(&h.inner) + extra,
        b.charged()
    );
    assert_eq!(h.managed_bytes(), Some(b.charged()));
    eprintln!(
        "public host {}-bit: Host={} Scope={} Pending={} ReadAccess={} extra={}",
        usize::BITS,
        size_of::<Host<'_>>(),
        size_of::<Scope<'_, '_, std::io::Cursor<&[u8]>>>(),
        size_of::<Pending<'_, '_, std::io::Cursor<&[u8]>>>(),
        size_of::<ReadAccess<'_, std::io::Cursor<&[u8]>>>(),
        extra
    );
}
#[test]
fn public_return_views_at_4096_silent_links_and_65536_deliveries_have_no_archive_term() {
    use super::super::super::tests::{frame, time, unknown};
    use super::super::tests::catalog_bound;
    use super::super::{page_bound, raw_bound};
    use std::time::{Duration, Instant};
    let q = 4096usize;
    let count = 65_536usize;
    let ps = [Premise::supported(
        PacketLayout::V24R1,
        None,
        "public Q flood",
    )];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(512 << 20);
    let mut h = Host::admit(&c, Some("caller assertion"), 1, &mut b).unwrap();
    let mut bytes = Vec::new();
    for id in 0..q {
        bytes.extend(setup(id as u16, 0, 1, b"A:b;"));
        bytes.extend(time(0xfffd, id as u8));
    }
    for i in 0..count {
        bytes.extend(frame(0xfffe, i as u8, 2, &[], false, false));
    }
    let mut stream = Stream::new(bytes, true);
    // Explicit reporting cost: at most 32 findings and 32 reading slots per
    // witness, at most 32 witnesses per affected owner. Each witness/source read
    // uses <=8 radix paths. No old text, archive count or total-Q allowance.
    fn returned(h: &Host<'_>) {
        for change in h.changes() {
            let rec = change.record();
            let _ = (
                change.event(),
                change.late_evidence_changed(),
                change.terminal_applied(),
                rec.ordinal(),
            );
            for evidence in rec.evidence() {
                let _ = evidence.findings().count();
                for r in evidence.readings() {
                    let _ = (r.kind(), r.status(), r.label());
                }
            }
        }
    }
    fn sample(
        s: &mut Scope<'_, '_, std::io::Cursor<Vec<u8>>>,
        b: &mut ManagedBudget,
        m: usize,
        t: usize,
        r: usize,
        k: usize,
        new: bool,
    ) -> (usize, usize, usize) {
        let a = s.host().active_count();
        let before = (
            crate::work_counter::raw_count(),
            crate::work_counter::page_count(),
            crate::work_counter::catalog_count(),
        );
        let (reader, buf, _) = s.read_access().unwrap().into_parts();
        let actual = reader.next_packet_into(buf, Instant::now() + Duration::from_secs(5));
        let mut p = s.project(&actual).unwrap();
        p.try_apply(b).unwrap();
        returned(p.host());
        let after = (
            crate::work_counter::raw_count() - before.0,
            crate::work_counter::page_count() - before.1,
            crate::work_counter::catalog_count() - before.2,
        );
        let l = usize::BITS as usize / 4 + 1;
        let owners = a + r + 2;
        let output_raw = 32 * (32 + 64) * owners;
        let output_pages = 32 * (8 * (l + 1)) * owners;
        assert!(
            after.0 <= raw_bound(m, 1, 1, a + r + 1, 1, new) + 8 + output_raw,
            "public raw {}",
            after.0
        );
        assert!(
            after.1
                <= page_bound(t, a + r + 1, m != 0 || new, new)
                    + (12 * l + 20) * a
                    + catalog_bound(r, k, new)
                    + output_pages,
            "public pages {}",
            after.1
        );
        assert!(
            after.2 <= catalog_bound(r, k, new),
            "public catalog {}",
            after.2
        );
        after
    }
    {
        let mut s = h
            .try_scope(&mut stream.reader, &mut stream.buf, None, None, &mut b)
            .unwrap();
        for _ in 0..q {
            sample(&mut s, &mut b, 4, 1, 0, 0, true);
            b.try_set_limit(b.charged()).unwrap();
            sample(&mut s, &mut b, 0, 0, 0, 1, false);
            b.try_set_limit(512 << 20).unwrap();
        }
        assert_eq!(s.host().active_count(), 0);
        assert_eq!(s.host().inner.catalog.pending(), q);
        b.try_set_limit(b.charged()).unwrap();
        let mut expected = None;
        for _ in 0..count {
            let cost = sample(&mut s, &mut b, 0, 0, 0, 0, false);
            if let Some(old) = expected {
                assert_eq!(cost, old)
            } else {
                expected = Some(cost)
            }
        }
        let before = crate::work_counter::catalog_count();
        s.inner
            .ready_bank_mut_for_test()
            .unwrap()
            .inner
            .observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        returned(s.host());
        assert!(crate::work_counter::catalog_count() - before <= catalog_bound(q, 0, false));
        let mut expected = None;
        for _ in 0..count {
            let before = (
                crate::work_counter::raw_count(),
                crate::work_counter::page_count(),
                crate::work_counter::catalog_count(),
            );
            s.inner
                .ready_bank_mut_for_test()
                .unwrap()
                .inner
                .observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
                .unwrap();
            returned(s.host());
            let cost = (
                crate::work_counter::raw_count() - before.0,
                crate::work_counter::page_count() - before.1,
                crate::work_counter::catalog_count() - before.2,
            );
            assert!(cost.2 <= catalog_bound(0, 0, false));
            if let Some(old) = expected {
                assert_eq!(cost, old)
            } else {
                expected = Some(cost)
            }
        }
        sample(&mut s, &mut b, 0, 0, q, 0, false);
        assert!(s.host().terminal().is_some());
        assert_eq!(s.host().inner.catalog.pending(), 0);
    }
    assert_eq!(
        super::super::tests::inventory(&h.inner) + h.extra,
        b.charged()
    );
    assert_eq!(h.managed_bytes(), Some(b.charged()));
}
#[test]
fn defensive_cursor_and_generation_refusals_preserve_the_whole_public_receiver() {
    use super::super::super::tests::frame;
    use super::super::tests::snapshot;
    use std::time::{Duration, Instant};
    for overflow in [false, true] {
        let ps = [Premise::supported(
            PacketLayout::V24R1,
            None,
            "defensive guard",
        )];
        let c = Context::explicit(&ps);
        let mut b = ManagedBudget::new(16 << 20);
        let mut h = Host::admit(&c, None, 1, &mut b).unwrap();
        let mut stream = Stream::new(frame(7, 0, 2, &[], false, false), true);
        let mut scope = h
            .try_scope(&mut stream.reader, &mut stream.buf, None, None, &mut b)
            .unwrap();
        // No public hook exists: deliberately corrupt only the private test receiver
        // after attachment, then check the real public error adapter/fence.
        let host = scope.inner.ready_bank_mut_for_test().unwrap();
        if overflow {
            host.inner.output.generation = u64::MAX;
        } else {
            host.inner.next_ordinal = 1;
        }
        let before = snapshot(&host.inner, &b);
        let (r, buf, _) = scope.read_access().unwrap().into_parts();
        let actual = r.next_packet_into(buf, Instant::now() + Duration::from_secs(5));
        let mut p = scope.project(&actual).unwrap();
        for _ in 0..2 {
            assert_eq!(
                p.try_apply(&mut b).unwrap_err().kind(),
                if overflow {
                    ErrorKind::SizeOverflow
                } else {
                    ErrorKind::SourceOrder
                }
            );
            assert_eq!(snapshot(&p.host().inner, &b), before);
            assert_eq!(p.host().managed_bytes(), Some(b.charged()));
            assert!(p.changes().is_none());
        }
    }
}

#[test]
fn defensive_error_projections_pin_rare_scalar_and_protocol_branches() {
    use super::super::super::super::AdmissionError;
    // Exhausting the u64 ingress ordinal needs 2^64 observations. Pin the adapter
    // directly; do not expose a public cursor setter or fake a current delivery.
    assert_eq!(
        Error::ingress(IngressError::OrdinalExhausted).kind(),
        ErrorKind::SizeOverflow
    );
    let e = Error::phase(PhaseError::Admission(AdmissionError::BudgetExhausted {
        phase: AdmissionPhase::Preflight,
        limit: usize::MAX,
        charged: usize::MAX,
        requested: Some(1),
        overflowed: true,
    }));
    // Actual current shape overflows normally arrive as PhaseError::Overflow.
    // This defensive scalar form must still preserve overflow, not plain budget refusal.
    assert_eq!(e.kind(), ErrorKind::SizeOverflow);
    assert!(e.budget().unwrap().overflowed());
    assert_eq!(e.requested_additional(), Some(1));
    assert_eq!(e.admission_phase(), Some(AdmissionPhase::Preflight));
    let budget = ManagedBudget::new(0).try_add(1).unwrap_err();
    // The public reserve(0) attachment cannot refuse under a healthy ledger;
    // its cfg(test) overdrawn fixture is separate. Pin this defensive conversion.
    let e = Error::delivery(DeliveryError::Budget(budget));
    assert_eq!(e.kind(), ErrorKind::BudgetExhausted);
    assert_eq!(e.budget(), Some(budget));
    assert_eq!(e.requested_additional(), Some(1));
    assert_eq!(e.admission_phase(), Some(AdmissionPhase::Preflight));
}

/// Interpretations: INT-011, INT-045, INT-051, INT-052
#[test]
fn public_delivery_and_views_match_an_independent_private_producer_on_real_traces() {
    use super::super::super::tests::{frame, time};
    use super::super::super::{Kind, Resolution};
    use crate::setup_sequence::mapped::producer_port::Read as _;
    use crate::traversal_ingress::Observation;
    use std::time::{Duration, Instant};

    fn apply(
        p: &mut Producer<'_>,
        o: &Observation<'_, '_>,
        b: &mut ManagedBudget,
    ) -> Result<Option<SetupStreamEvent>, PhaseError> {
        match o {
            Observation::Packet(raw) => p.dispatch(raw, b, &mut Work::default()),
            Observation::Terminal { .. } | Observation::Fused(_) => {
                p.terminal(o, b, &mut Work::default()).map(|_| None)
            }
            _ => panic!("fixture has no core refusal"),
        }
    }
    fn kind(e: &PhaseError) -> ErrorKind {
        match e {
            PhaseError::Capacity => ErrorKind::ActiveCapacityExceeded,
            PhaseError::UnavailableSeed => ErrorKind::UnavailableSeed,
            PhaseError::UnavailableMembership | PhaseError::ExistingAppendUnavailable => {
                ErrorKind::UnavailableMembership
            }
            PhaseError::Admission(
                super::super::super::super::AdmissionError::BudgetExhausted { .. },
            ) => ErrorKind::BudgetExhausted,
            _ => panic!("unexpected differential error: {e:?}"),
        }
    }
    fn compare_error(left: &Error, right: &PhaseError) {
        assert_eq!(left.kind(), kind(right));
        if let PhaseError::Admission(
            super::super::super::super::AdmissionError::BudgetExhausted {
                phase,
                requested,
                overflowed,
                ..
            },
        ) = right
        {
            assert_eq!(left.admission_phase(), Some(*phase));
            assert_eq!(left.requested_additional(), *requested);
            assert_eq!(
                left.budget().map(|b| b.overflowed()),
                requested.map(|_| *overflowed)
            );
        } else {
            assert_eq!(left.admission_phase(), None);
            assert_eq!(left.requested_additional(), None);
            assert_eq!(left.budget(), None);
        }
    }
    fn compare(h: &Host<'_>, p: &Producer<'_>) {
        assert_eq!(
            (h.record_count(), h.active_count()),
            (p.owner_count(), p.active_count())
        );
        assert_eq!(
            format!("{:?}", h.pending_summary()),
            format!(
                "{:?}",
                p.pending_summary().map(crate::SetupSummary::borrowed)
            )
        );
        assert_eq!(h.pending_range(), p.recipient.pretext());
        let changes: Vec<_> = h
            .changes()
            .map(|c| {
                (
                    c.record().ordinal(),
                    c.event(),
                    c.late_evidence_changed(),
                    c.terminal_applied(),
                )
            })
            .collect();
        let expected: Vec<_> = p
            .output
            .iter(&p.owners)
            .map(|(i, e, l)| (i, e, l, p.terminal.is_some()))
            .collect();
        assert_eq!(changes, expected);
        assert_eq!(h.terminal().is_some(), p.terminal.is_some());
        if let Some(t) = p.terminal {
            use crate::traversal_ingress::Terminal as T;
            let (k, pos) = match t {
                T::Clean { position } => (TerminalKind::Clean, position),
                T::Tail { position, .. } => (TerminalKind::Tail, position),
                T::Error(e) => (TerminalKind::Error, e.position),
            };
            assert_eq!(
                (
                    h.terminal().unwrap().kind(),
                    h.terminal().unwrap().position()
                ),
                (k, pos)
            );
        }
        for (id, r) in h.records().enumerate() {
            let o = get(&p.owners, id).unwrap();
            assert_eq!(
                (r.ordinal(), r.channel(), r.is_active(), r.text_len()),
                (
                    id,
                    o.mapped.state().channel(),
                    o.membership.is_some(),
                    o.mapped.text_len()
                )
            );
            assert_eq!(
                r.phase(),
                match o.phase.kind {
                    Kind::Initial => Phase::Initial,
                    Kind::Update => Phase::Update,
                }
            );
            let expected_text: Vec<_> = (0..o.mapped.pair_count())
                .flat_map(|i| {
                    o.mapped
                        .pair(i)
                        .unwrap()
                        .fragment()
                        .text_bytes()
                        .iter()
                        .copied()
                })
                .collect();
            assert_eq!(
                r.text_spans().flatten().copied().collect::<Vec<_>>(),
                expected_text
            );
            let full = crate::Span::new(0, r.text_len(), r.text_len()).unwrap();
            assert_eq!(
                r.text_range(full)
                    .unwrap()
                    .flatten()
                    .copied()
                    .collect::<Vec<_>>(),
                expected_text
            );
            let mut maps = Vec::new();
            let mut base = 0;
            for i in 0..o.mapped.pair_count() {
                let pair = o.mapped.pair(i).unwrap();
                let n = pair.fragment().text_bytes().len();
                for mut m in pair
                    .provenance()
                    .map_range(crate::Span::new(0, n, n).unwrap())
                    .unwrap()
                {
                    m.fragment_ordinal = i;
                    m.assembled = crate::Span::new(
                        base + m.assembled.start(),
                        m.assembled.len(),
                        r.text_len(),
                    )
                    .unwrap();
                    maps.push(format!("{m:?}"));
                }
                base += n;
            }
            assert_eq!(
                r.map_range(full)
                    .unwrap()
                    .map(|m| format!("{m:?}"))
                    .collect::<Vec<_>>(),
                maps
            );
            let f = o.mapped.frames();
            let mut w = crate::paged_slots::Work::default();
            let frames: Vec<_> = (0..f.frame_count())
                .map(|i| *f.frame(i, &mut w).unwrap())
                .chain(f.suffix())
                .collect();
            assert_eq!(r.frames().collect::<Vec<_>>(), frames);
            assert_eq!(r.receipts().count(), o.mapped.receipt_count());
            for (n, receipt) in r.receipts().enumerate() {
                let e = o.mapped.entry(n).unwrap();
                assert_eq!(
                    (
                        receipt.record_ordinal(),
                        receipt.ordinal(),
                        receipt.event(),
                        receipt.scope(),
                        receipt.before(),
                        receipt.after(),
                        receipt.pair_ordinal()
                    ),
                    (
                        id,
                        Some(n),
                        e.event,
                        e.scope,
                        e.before,
                        e.after,
                        e.pair_ordinal
                    )
                );
                assert_eq!(
                    format!("{:?}", receipt.summary()),
                    format!("{:?}", Some(crate::SetupSummary::borrowed(&e.summary.data)))
                );
                assert_eq!(receipt.pretext(), e.summary.pretext);
                assert_eq!(
                    receipt
                        .closed_by()
                        .map(|r| (r.record_ordinal(), r.ordinal().unwrap())),
                    e.summary.closed_by().map(|l| (l.owner, l.ordinal))
                );
            }
            assert_eq!(
                r.join_witnesses()
                    .map(|w| (
                        w.event(),
                        w.scope(),
                        w.installs_first_stop(),
                        w.installs_first_unavailable(),
                        w.installs_unavailable_barrier()
                    ))
                    .collect::<Vec<_>>(),
                o.mapped
                    .join_witnesses()
                    .map(|w| (
                        w.receipt.event,
                        w.receipt.scope,
                        w.changed[0],
                        w.changed[1],
                        w.changed[2]
                    ))
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                r.seal().map(|s| (s.origin(), s.packet_end())),
                o.phase.seal.map(|b| (b.origin, b.packet_end))
            );
            assert_eq!(r.evidence().count(), o.phase.len);
            for (n, e) in r.evidence().enumerate() {
                let w = o.phase.witnesses[n].as_ref().unwrap();
                assert_eq!(e.origin(), w.origin);
                let expected_findings: Vec<_> = Finding::ALL
                    .into_iter()
                    .enumerate()
                    .filter_map(|(bit, f)| (w.mask & (1u32 << bit) != 0).then_some(f))
                    .collect();
                assert_eq!(e.findings().collect::<Vec<_>>(), expected_findings);
                assert_eq!(
                    format!("{:?}", e.packet_info()),
                    format!("{:?}", p.resolve(&w.source))
                );
                // Independent core authorization oracle for the public reading.
                for reading in e.readings().filter(|r| r.kind() == ReadingKind::Framing) {
                    let (status, offset) = match p
                        .resolve(&w.source)
                        .unwrap()
                        .admission
                        .authorization
                    {
                        irig106_core::Authorization::WithinSoft => (ReadingStatus::Passed, None),
                        irig106_core::Authorization::NextHeader { offset, .. } => {
                            (ReadingStatus::Passed, Some(offset))
                        }
                        irig106_core::Authorization::StreamOptIn => (ReadingStatus::Withheld, None),
                        irig106_core::Authorization::Unconfirmed(
                            irig106_core::UnconfirmedReason::ExactEof,
                        ) => (ReadingStatus::Supported, None),
                        _ => panic!("no future evidence fabricated"),
                    };
                    assert_eq!((reading.status(), reading.offset()), (status, offset));
                }
            }
            assert_eq!(r.continuity().is_some(), o.phase.recent.is_some());
            if let Some(recent) = o.phase.recent {
                let c = r.continuity().unwrap();
                let (status, event, text) = match recent.resolution {
                    None => (ContinuityStatus::Pending, None, None),
                    Some(Resolution::Packet { event, text }) => (
                        ContinuityStatus::Packet,
                        Some(event),
                        text.map(|l| (l.owner, l.ordinal)),
                    ),
                    Some(Resolution::Terminal(_)) => (ContinuityStatus::Terminal, None, None),
                };
                assert_eq!(
                    (
                        c.status(),
                        c.event(),
                        c.text_receipt()
                            .map(|r| (r.record_ordinal(), r.ordinal().unwrap()))
                    ),
                    (status, event, text)
                );
                assert_eq!(
                    c.first_uncertainty(),
                    recent.join.first_unavailable().map(|e| e.observation())
                );
                assert_eq!(
                    format!("{:?}", c.packet_info()),
                    format!("{:?}", p.continuity_packet_info(id))
                );
            }
        }
    }

    let mut refusals = 0;
    let mut retries = 0;
    let mut terminals = 0;
    let mut retired = 0;
    for case in 0..256u64 {
        let ps = [Premise::supported(
            PacketLayout::V24R1,
            Some(9),
            "differential",
        )];
        let context = Context::explicit(&ps);
        let label = Some("same asserted start");
        let capacity = if case % 4 == 0 { 1 } else { 8 };
        let mut budget = ManagedBudget::new(32 << 20);
        let mut private_budget = ManagedBudget::new(32 << 20);
        let mut host = Host::admit(&context, label, capacity, &mut budget).unwrap();
        let mut private = Producer::admit(
            &context,
            SessionStart { label },
            capacity,
            &mut private_budget,
        )
        .unwrap();
        let mut word = 0x2545_f491_4f6c_dd1du64 ^ case.wrapping_mul(0x9e37_79b9);
        let mut wire = if case % 2 == 0 {
            Vec::new()
        } else {
            vec![0; 7]
        };
        let mut actions = Vec::new();
        let mut seq = [0u8; 2];
        for step in 0..12 {
            word ^= word << 13;
            word ^= word >> 7;
            word ^= word << 17;
            let a = if step == 0 {
                2 + (case as usize % 2)
            } else {
                (word as usize) % 9
            };
            if a == 5 {
                continue;
            } // pause is no read, projection or terminal
            if a == 7 {
                break;
            }
            let channel = if a == 1 || a == 3 { 1 } else { 0 };
            let bytes = match a {
                2 | 3 | 6 => setup(
                    7 + channel as u16,
                    seq[channel],
                    ((word >> 33) & 1) as u8,
                    if word & 32 == 0 { b"" } else { b"A:b;" },
                ),
                4 => time(9, step),
                _ => frame(7 + channel as u16, seq[channel], 2, &[], false, false),
            };
            if a != 4 {
                seq[channel] = seq[channel].wrapping_add(1)
            }
            wire.extend(bytes);
            actions.push(a);
        }
        if case % 3 == 0 {
            wire.extend([0; 40]);
        }
        let mut public_stream = Stream::new(wire.clone(), true);
        let mut private_stream = Stream::new(wire, true);
        let mut scope = host
            .try_scope(
                &mut public_stream.reader,
                &mut public_stream.buf,
                Some(3),
                Some(9),
                &mut budget,
            )
            .unwrap();
        for step in 0..actions.len() + 2 {
            let (r, b, _) = scope.read_access().unwrap().into_parts();
            let actual = r.next_packet_into(b, Instant::now() + Duration::from_secs(5));
            let right = private_stream.reader.next_packet_into(
                &mut private_stream.buf,
                Instant::now() + Duration::from_secs(5),
            );
            let observation = private_stream
                .ingress
                .observe(&private_stream.reader, &private_stream.buf, &right)
                .unwrap();
            let mut pending = scope.project(&actual).unwrap();
            let before = super::super::tests::snapshot(&private, &private_budget);
            let public_before = super::super::tests::snapshot(&pending.host().inner, &budget);
            if actions.get(step) == Some(&6) {
                budget.try_set_limit(budget.charged()).unwrap();
                private_budget
                    .try_set_limit(private_budget.charged())
                    .unwrap();
                let left = pending.try_apply(&mut budget).unwrap_err();
                let right = apply(&mut private, &observation, &mut private_budget).unwrap_err();
                compare_error(&left, &right);
                assert_eq!(
                    super::super::tests::snapshot(&private, &private_budget),
                    before
                );
                assert_eq!(
                    super::super::tests::snapshot(&pending.host().inner, &budget),
                    public_before
                );
                budget.try_set_limit(32 << 20).unwrap();
                private_budget.try_set_limit(32 << 20).unwrap();
                retries += 1;
            }
            let left = pending.try_apply(&mut budget);
            let right = apply(&mut private, &observation, &mut private_budget);
            match (left, right) {
                (Ok(l), Ok(r)) => assert_eq!(l, r),
                (Err(l), Err(r)) => {
                    compare_error(&l, &r);
                    refusals += 1;
                    assert!(pending.changes().is_none());
                    compare(pending.host(), &private);
                    break;
                }
                (l, r) => panic!("case {case} step {step}: {l:?} vs {r:?}"),
            }
            compare(pending.host(), &private);
            assert_eq!(pending.host().managed_bytes(), Some(budget.charged()));
            assert_eq!(
                super::super::tests::inventory(&private),
                private_budget.charged()
            );
            assert_eq!(
                super::super::tests::inventory(&pending.host().inner) + pending.host().extra,
                budget.charged()
            );
            if matches!(observation, Observation::Terminal { .. }) {
                terminals += 1;
            }
            if step == actions.len() + 1 {
                retired += private.owner_count() - private.active_count();
            }
        }
    }
    assert!(
        refusals > 0 && retries > 0 && terminals > 0 && retired > 0,
        "nonvacuous differential: {refusals}/{retries}/{terminals}/{retired}"
    );
}
