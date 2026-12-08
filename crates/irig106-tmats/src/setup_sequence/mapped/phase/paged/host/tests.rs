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
