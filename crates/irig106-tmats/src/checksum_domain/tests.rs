// Explicit scope removal pins that dropping query controls never refunds the ledger.
#![allow(clippy::drop_non_drop)]
use super::*;

fn unhex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
/// Interpretations: INT-018, INT-036, INT-038
#[test]
fn checksum_domains_preserve_exact_literal_bytes_at_every_short_partition() {
    for line in include_str!("../../tests/data/checksum/domains.tsv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        let input = unhex(f[1]);
        let expected = unhex(f[4]);
        let omit = if f[2] == "-1" {
            None
        } else {
            let lo = f[2].parse::<usize>().unwrap();
            let hi = f[3].parse::<usize>().unwrap();
            Some(Span::new(lo, hi - lo, input.len()).unwrap())
        };
        // Every two-cut partition, with empty contributors, includes cuts
        // inside the excluded projected name and both sides of its semicolon.
        for lo in 0..=input.len() {
            for hi in lo..=input.len() {
                let chunks = [&input[..lo], &[], &input[lo..hi], &[], &input[hi..]];
                let mut budget = ManagedBudget::new(1 << 20);
                let mut w = Workspace::admit_with(&mut budget, || Raw::new(&chunks)).unwrap();
                let charge = budget.charged();
                let mut work = Work::default();
                let mut parts = w
                    .recipe(Carrier::RawText, omit)
                    .unwrap()
                    .parts(&mut work)
                    .unwrap();
                let mut bytes = Vec::new();
                let mut positions = Vec::new();
                for (start, b) in parts.by_ref() {
                    assert!(!b.is_empty());
                    positions.extend(start..start + b.len());
                    bytes.extend_from_slice(b);
                }
                assert!(parts.next().is_none());
                assert!(parts.next().is_none());
                assert_eq!(bytes, expected, "{} {lo} {hi}", f[0]);
                let want: Vec<_> = (0..input.len())
                    .filter(|&n| omit.is_none_or(|s| n < s.start() || n >= s.start() + s.len()))
                    .collect();
                assert_eq!(positions, want);
                assert_eq!(work.chunks, 5);
                assert_eq!(work.bytes, input.len());
                assert!(work.transitions <= 6);
                assert_eq!(budget.charged(), charge);
            }
        }
    }
}
#[test]
fn checksum_domain_refusals_are_unavailable_and_leave_source_and_ledger_exact() {
    let chunks: [&[u8]; 1] = [b"G\\SHA:0;"];
    let mut b = ManagedBudget::new(1 << 20);
    let mut w = Workspace::admit_with(&mut b, || Raw::new(&chunks)).unwrap();
    let charge = b.charged();
    for carrier in [
        Carrier::PacketData,
        Carrier::SecondaryHeader,
        Carrier::Format4,
        Carrier::Flex,
    ] {
        let e = w.recipe(carrier, None).err().unwrap();
        assert_eq!(e, Refusal::WrongDomain);
        assert_eq!(e.label(), "Unavailable");
        assert_eq!(e.cause(), "carrier is not a raw TMATS text domain");
    }
    for span in [Span::new(8, 0, 8).unwrap(), Span::new(8, 1, 9).unwrap()] {
        let e = w.recipe(Carrier::RawText, Some(span)).err().unwrap();
        assert_eq!(e, Refusal::InvalidExclusion);
        assert_eq!(e.label(), "Unavailable");
        assert_eq!(e.cause(), "invalid raw exclusion");
    }
    for fault in 0..3 {
        let mut r = w.recipe(Carrier::RawText, None).unwrap();
        match fault {
            0 => r.receiver ^= 1,
            1 => r.identity[0] ^= 1,
            _ => r.extent += 1,
        }
        let e = r.parts(&mut Work::default()).err().unwrap();
        assert_eq!(e, Refusal::SourceChanged);
        assert_eq!(e.label(), "Unavailable");
        assert_eq!(e.cause(), "raw source identity or extent changed");
    }
    assert_eq!(w.source.chunks, chunks);
    assert_eq!(b.charged(), charge);
    // Same workspace is reusable once the refused exclusive recipe is gone.
    let mut work = Work::default();
    assert_eq!(
        w.recipe(Carrier::RawText, None)
            .unwrap()
            .parts(&mut work)
            .unwrap()
            .count(),
        1
    );
}
#[test]
fn checksum_workspace_has_one_preflight_charge_no_refund_or_retained_reservation() {
    let chunks: [&[u8]; 1] = [b"a"];
    let expected = size_of::<Workspace<Raw<'_>>>()
        + size_of::<Recipe<'_, Raw<'_>>>()
        + size_of::<Parts<'_, Raw<'_>>>()
        + size_of::<Result<Parts<'_, Raw<'_>>, Refusal>>()
        + size_of::<Result<Recipe<'_, Raw<'_>>, Refusal>>()
        + size_of::<Work>()
        + size_of::<Admission>();
    assert_eq!(Workspace::<Raw<'_>>::charge(), expected);
    let mut b = ManagedBudget::new(expected - 1);
    let e = Workspace::<Raw<'_>>::admit_with(&mut b, || panic!("factory before full reservation"))
        .err()
        .unwrap();
    match e {
        Admission::Budget(e) => {
            assert_eq!(e.requested(), expected);
            assert_eq!(e.charged(), 0);
        }
        _ => panic!(),
    }
    assert_eq!(b.charged(), 0);
    b.try_set_limit(expected).unwrap();
    let e = Workspace::<Raw<'_>>::admit_with(&mut b, || Err(Refusal::SourceChanged))
        .err()
        .unwrap();
    assert!(matches!(e, Admission::Source(Refusal::SourceChanged)));
    assert_eq!(b.charged(), 0);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = Workspace::<Raw<'_>>::admit_with(&mut b, || panic!("unwind"));
        }))
        .is_err()
    );
    assert_eq!(b.charged(), 0);
    let mut w = Workspace::admit_with(&mut b, || Raw::new(&chunks)).unwrap();
    assert_eq!(b.charged(), expected);
    let r = w.recipe(Carrier::RawText, None).unwrap();
    b.try_set_limit(expected + 1).unwrap(); // no outstanding reservation
    b.try_set_limit(expected).unwrap();
    let mut work = Work::default();
    assert_eq!(r.parts(&mut work).unwrap().count(), 1);
    drop(w);
    assert_eq!(b.charged(), expected); // no Drop refund
    #[cfg(target_pointer_width = "64")]
    assert_eq!(expected, 400);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(expected, 200);
    eprintln!("checksum workspace {}-bit: {expected}", usize::BITS);
}

#[test]
fn checksum_all_partitions_of_short_seeds_preserve_exact_domain_and_single_cursor_work() {
    for (raw, omit, expected) in [
        (&b"a;\0\x80"[..], None, &b"a;\0\x80"[..]),
        (
            &b"a;G\\SHA:0;z;"[..],
            Some(Span::new(2, 8, 12).unwrap()),
            &b"a;z;"[..],
        ),
    ] {
        for encoding in 0..(1usize << (raw.len() - 1)) {
            let mut chunks = vec![&[][..]];
            let mut start = 0;
            for end in 1..=raw.len() {
                if end == raw.len() || encoding & (1 << (end - 1)) != 0 {
                    chunks.push(&raw[start..end]);
                    chunks.push(&[]);
                    start = end;
                }
            }
            let mut b = ManagedBudget::new(1 << 20);
            let mut w = Workspace::admit_with(&mut b, || Raw::new(&chunks)).unwrap();
            let mut work = Work::default();
            let bytes: Vec<_> = w
                .recipe(Carrier::RawText, omit)
                .unwrap()
                .parts(&mut work)
                .unwrap()
                .flat_map(|(_, b)| b.iter().copied())
                .collect();
            assert_eq!(bytes, expected);
            assert_eq!(work.chunks, chunks.len());
            assert_eq!(work.bytes, raw.len());
            assert!(work.transitions <= chunks.len() + 1);
        }
    }
    let mut b = ManagedBudget::new(1 << 20);
    let mut w = Workspace::admit_with(&mut b, || Raw::new(&[])).unwrap();
    let mut work = Work::default();
    let mut p = w
        .recipe(Carrier::RawText, None)
        .unwrap()
        .parts(&mut work)
        .unwrap();
    assert!(p.next().is_none());
    assert!(p.next().is_none());
    assert_eq!(work, Work::default());
}

#[test]
fn checksum_query_counter_observes_explicit_raw_recipe_and_drain() {
    let chunks: [&[u8]; 3] = [b"A:", b"", b"b;"];
    let mut b = ManagedBudget::new(1 << 20);
    let mut workspace = Workspace::admit_with(&mut b, || Raw::new(&chunks)).unwrap();
    let before = query_count();
    let recipe = workspace.recipe(Carrier::RawText, None).unwrap();
    assert_eq!(query_count() - before, 1, "the explicit recipe must count");
    let mut work = Work::default();
    let mut parts = recipe.parts(&mut work).unwrap();
    assert_eq!(parts.by_ref().count(), 2);
    // One recipe + two yielded chunks + the draining None. Literal, not an
    // allowance derived from the counter or its own implementation output.
    assert_eq!(query_count() - before, 4);
    assert!(parts.next().is_none());
    assert_eq!(query_count() - before, 5);
}
