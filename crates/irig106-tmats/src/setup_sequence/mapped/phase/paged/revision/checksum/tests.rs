// Explicit scope removal pins that dropping query controls never refunds the ledger.
#![allow(clippy::drop_non_drop)]
use crate::checksum_domain::{Carrier, Refusal, Source, Work as DomainWork, Workspace};
use crate::setup_sequence::mapped::phase::{
    SessionStart, Work,
    paged::{
        Producer,
        tests::{inventory, snapshot},
    },
    tests::{Stream, frame, in_context, setup, time},
};
use crate::{ManagedBudget, Span, setup_layout::ExactSetupLayout};
use std::time::{Duration, Instant};

fn unhex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
/// Interpretations: INT-018, INT-036, INT-038
#[test]
fn checksum_actual_frozen_revision_domains_match_literal_fixtures_across_pair_seams() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for line in include_str!("../../../../../../../tests/data/checksum/domains.tsv")
            .lines()
            .skip(1)
        {
            let f: Vec<_> = line.split('\t').collect();
            let text = unhex(f[1]);
            let expected = unhex(f[4]);
            let omit = if f[2] == "-1" {
                None
            } else {
                let lo = f[2].parse::<usize>().unwrap();
                let hi = f[3].parse::<usize>().unwrap();
                Some(Span::new(lo, hi - lo, text.len()).unwrap())
            };
            for seam in 0..=text.len() {
                let chunks = [&[][..], &text[..seam], &[][..], &text[seam..]];
                let bytes = chunks
                    .iter()
                    .enumerate()
                    .flat_map(|(i, b)| setup(7, i as u8, 0, b))
                    .collect();
                let mut s = Stream::new(bytes, true);
                let mut b = ManagedBudget::new(16 << 20);
                let mut p = Producer::admit(
                    c,
                    SessionStart {
                        label: Some("synthetic"),
                    },
                    1,
                    &mut b,
                )
                .unwrap();
                for _ in 0..chunks.len() {
                    s.packet(|r| p.dispatch(r, &mut b, &mut Work::default()).unwrap());
                }
                assert!(
                    p.revision(0).unwrap().is_none(),
                    "open bytes do not implement frozen Source"
                );
                let outcome = s
                    .reader
                    .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
                let observation = s.ingress.observe(&s.reader, &s.buf, &outcome).unwrap();
                p.terminal(&observation, &mut b, &mut Work::default())
                    .unwrap();
                assert_eq!(b.charged(), inventory(&p));
                drop(s); // Q22: no reader, buffer or pool credit remains
                let before = snapshot(&p, &b);
                let r = p.revision(0).unwrap().unwrap();
                assert_eq!(r.owner(), 0);
                assert_eq!(r.pair_count(), 4);
                let id = r.identity();
                assert_eq!(id[0], std::ptr::from_ref(&p).addr());
                assert_eq!(id[1], std::ptr::from_ref(r.owner).addr());
                assert_eq!(id[2], r.owner());
                let charge = Workspace::<super::super::Revision<'_, '_>>::charge();
                #[cfg(target_pointer_width = "64")]
                assert_eq!(charge, 400);
                #[cfg(target_pointer_width = "32")]
                assert_eq!(charge, 200);
                let before_charge = b.charged();
                let mut workspace = Workspace::admit_with(&mut b, || Ok(r)).unwrap();
                assert_eq!(b.charged(), before_charge + charge);
                b.try_set_limit(b.charged()).unwrap();
                let mut work = DomainWork::default();
                let pages = crate::work_counter::page_count();
                let raw = crate::work_counter::raw_count();
                let mut actual = Vec::new();
                let mut positions = Vec::new();
                for (base, bytes) in workspace
                    .recipe(Carrier::RawText, omit)
                    .unwrap()
                    .parts(&mut work)
                    .unwrap()
                {
                    positions.extend(base..base + bytes.len());
                    actual.extend_from_slice(bytes);
                }
                assert_eq!(actual, expected, "{} seam {seam}", f[0]);
                let wanted: Vec<_> = (0..text.len())
                    .filter(|&i| omit.is_none_or(|s| i < s.start() || i >= s.start() + s.len()))
                    .collect();
                assert_eq!(positions, wanted);
                assert_eq!(work.bytes, text.len());
                assert!(work.chunks <= 4);
                assert!(work.transitions <= 5);
                assert_eq!(crate::work_counter::raw_count() - raw, text.len() + 4);
                assert!(
                    crate::work_counter::page_count() - pages <= 4 * (usize::BITS as usize / 4 + 1)
                );
                drop(workspace);
                assert_eq!(p.revision(0).unwrap().unwrap().identity(), id);
                b.try_release(charge).unwrap(); // explicit scope removal; never Drop refund
                // Only the independent caller-owned query controls were removed.
                assert_eq!(snapshot(&p, &b), before);
            }
        }
    });
}
/// Interpretations: INT-034, INT-045
#[test]
fn checksum_recipe_never_upgrades_integrity_or_clears_assessment_prerequisites() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for (verify, bad, absent) in [
            (true, false, false),
            (false, false, false),
            (true, true, false),
            (true, false, true),
        ] {
            let mut first = frame(7, 0, 1, b"\x0e\x01\0\0G\\SHA:2-ABC;A:b;", bad, false);
            if absent {
                first[14] = 0;
                crate::setup_sequence::mapped::phase::tests::header(&mut first);
            }
            let bytes = [first, time(9, 1)].concat();
            let mut stream = Stream::new(bytes, verify);
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = Producer::admit(
                c,
                SessionStart {
                    label: Some("synthetic"),
                },
                1,
                &mut b,
            )
            .unwrap();
            for _ in 0..2 {
                stream.packet(|r| p.dispatch(r, &mut b, &mut Work::default()).unwrap());
            }
            let outcome = stream
                .reader
                .next_packet_into(&mut stream.buf, Instant::now() + Duration::from_secs(10));
            let observation = stream
                .ingress
                .observe(&stream.reader, &stream.buf, &outcome)
                .unwrap();
            p.terminal(&observation, &mut b, &mut Work::default())
                .unwrap();
            let before = snapshot(&p, &b);
            let r = p.revision(0).unwrap().unwrap();
            let charge = Workspace::<super::super::Revision<'_, '_>>::charge();
            let mut w = Workspace::admit_with(&mut b, || Ok(r)).unwrap();
            // A bad stored spelling is irrelevant to this mechanical recipe.
            let mut work = DomainWork::default();
            let domain: Vec<_> = w
                .recipe(Carrier::RawText, Some(Span::new(0, 12, 16).unwrap()))
                .unwrap()
                .parts(&mut work)
                .unwrap()
                .flat_map(|(_, b)| b.iter().copied())
                .collect();
            assert_eq!(domain, b"A:b;");
            assert_eq!(
                w.recipe(Carrier::Format4, None).err(),
                Some(Refusal::WrongDomain)
            );
            drop(w);
            b.try_release(charge).unwrap();
            assert_eq!(
                snapshot(&p, &b),
                before,
                "DATA/evidence/assessments stay byte-identical in both directions"
            );
            let rendered = p.assessment(0, None).unwrap().to_string();
            assert!(rendered.contains("SHA prerequisites"));
            assert!(rendered.contains("pending reviewed registry"));
        }
    });
}

#[test]
fn checksum_explicit_query_work_has_no_other_owner_or_receipt_archive_term() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut samples = None;
        for history in [4usize, 4096] {
            // Owner 0 is fixed; owner 1 has a growing archive of empty pairs.
            let bytes = std::iter::once(setup(7, 0, 0, b"A:b;G\\SHA:0;Z:x;"))
                .chain((0..history).map(|i| setup(8, i as u8, 0, b"")))
                .flatten()
                .collect();
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(64 << 20);
            let mut p = Producer::admit(c, SessionStart { label: None }, 2, &mut b).unwrap();
            for _ in 0..=history {
                s.packet(|r| p.dispatch(r, &mut b, &mut Work::default()).unwrap());
            }
            let outcome = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
            let observation = s.ingress.observe(&s.reader, &s.buf, &outcome).unwrap();
            p.terminal(&observation, &mut b, &mut Work::default())
                .unwrap();
            let first = p.revision(0).unwrap().unwrap();
            let other = p.revision(1).unwrap().unwrap();
            assert_eq!(first.identity()[2], 0);
            assert_eq!(other.identity()[2], 1);
            assert_ne!(first.identity()[1], other.identity()[1]);
            assert_eq!(first.identity()[0], other.identity()[0]);
            let mut w = Workspace::admit_with(&mut b, || Ok(first)).unwrap();
            let mut work = DomainWork::default();
            let before = (
                crate::work_counter::raw_count(),
                crate::work_counter::page_count(),
            );
            let pieces: Vec<_> = w
                .recipe(Carrier::RawText, Some(Span::new(4, 8, 16).unwrap()))
                .unwrap()
                .parts(&mut work)
                .unwrap()
                .collect();
            assert_eq!(pieces, vec![(0, &b"A:b;"[..]), (12, &b"Z:x;"[..])]);
            let measured = (
                crate::work_counter::raw_count() - before.0,
                crate::work_counter::page_count() - before.1,
                work.chunks,
                work.bytes,
                work.transitions,
            );
            assert_eq!(measured.0, 17);
            assert_eq!(measured.2, 1);
            assert_eq!(measured.3, 16);
            assert_eq!(measured.4, 2);
            assert_eq!(
                measured.1, 2,
                "one leaf pair lookup, no other owner/history/frame/receipt/map work"
            );
            if let Some(old) = samples {
                assert_eq!(old, measured);
            } else {
                samples = Some(measured);
            }
        }
    });
}

#[test]
fn checksum_query_counter_observes_explicit_paged_recipe_and_drain() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut stream = Stream::new(
            [
                setup(7, 0, 0, b"A:"),
                setup(7, 1, 0, b""),
                setup(7, 2, 0, b"b;"),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = Producer::admit(c, SessionStart { label: None }, 1, &mut b).unwrap();
        for _ in 0..3 {
            stream.packet(|r| p.dispatch(r, &mut b, &mut Work::default()).unwrap());
        }
        let outcome = stream
            .reader
            .next_packet_into(&mut stream.buf, Instant::now() + Duration::from_secs(10));
        let observation = stream
            .ingress
            .observe(&stream.reader, &stream.buf, &outcome)
            .unwrap();
        p.terminal(&observation, &mut b, &mut Work::default())
            .unwrap();
        let mut workspace =
            Workspace::admit_with(&mut b, || Ok(p.revision(0).unwrap().unwrap())).unwrap();
        let before = crate::checksum_domain::query_count();
        let recipe = workspace.recipe(Carrier::RawText, None).unwrap();
        assert_eq!(crate::checksum_domain::query_count() - before, 1);
        let mut work = DomainWork::default();
        let mut parts = recipe.parts(&mut work).unwrap();
        assert_eq!(parts.next(), Some((0, &b"A:"[..])));
        assert_eq!(parts.next(), Some((2, &b"b;"[..])));
        assert!(parts.next().is_none());
        assert_eq!(
            crate::checksum_domain::query_count() - before,
            4,
            "one recipe, two nonempty paged chunks, one draining None"
        );
        assert!(parts.next().is_none());
        assert_eq!(crate::checksum_domain::query_count() - before, 5);
    });
}
