use irig106_tmats::{IndexToken, ManagedBudget, Span, TmatsDocument};

fn token(doc: &TmatsDocument) -> IndexToken<'_> {
    doc.index_token(Span::new(0, doc.source_bytes().len(), doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}

/// Interpretations: INT-038
#[test]
fn literal_carries_borrows_and_machine_width_boundaries_are_canonical() {
    type Case = (&'static [u8], &'static [u8], Option<&'static [u8]>);
    let cases: &[Case] = &[
        (b"0", b"1", None),
        (b"000", b"1", None),
        (b"1", b"2", Some(b"0")),
        (b"01", b"2", Some(b"0")),
        (b"8", b"9", Some(b"7")),
        (b"9", b"10", Some(b"8")),
        (b"10", b"11", Some(b"9")),
        (b"11", b"12", Some(b"10")),
        (b"19", b"20", Some(b"18")),
        (b"99", b"100", Some(b"98")),
        (b"100", b"101", Some(b"99")),
        (b"101", b"102", Some(b"100")),
        (b"1090", b"1091", Some(b"1089")),
        (b"1099", b"1100", Some(b"1098")),
        (b"0\r9\n9", b"100", Some(b"98")),
        (b"4294967295", b"4294967296", Some(b"4294967294")),
        (
            b"18446744073709551615",
            b"18446744073709551616",
            Some(b"18446744073709551614"),
        ),
        (
            b"18446744073709551616",
            b"18446744073709551617",
            Some(b"18446744073709551615"),
        ),
        (
            b"9999999999999999999999999999999999999999",
            b"10000000000000000000000000000000000000000",
            Some(b"9999999999999999999999999999999999999998"),
        ),
    ];
    for &(raw, next, previous) in cases {
        let doc = TmatsDocument::copy_source(raw).unwrap();
        let t = token(&doc);
        assert_eq!(t.successor_digits().collect::<Vec<_>>(), next, "{raw:?}");
        assert_eq!(
            t.predecessor_digits()
                .map(|i| i.collect::<Vec<_>>())
                .as_deref(),
            previous,
            "{raw:?}"
        );
        assert_eq!(t.raw_bytes(), raw);
        assert_eq!(t.raw_bytes().as_ptr(), doc.source_bytes().as_ptr());
    }
}

/// Interpretations: INT-038
#[test]
fn bounded_arithmetic_oracle_checks_every_value_and_fresh_fused_iterators() {
    for n in 0..=10_000_u32 {
        let raw = format!("000{n}");
        let doc = TmatsDocument::copy_source(raw.as_bytes()).unwrap();
        let t = token(&doc);
        let expected = (n + 1).to_string();
        let mut next = t.successor_digits();
        for &b in expected.as_bytes() {
            assert_eq!(next.next(), Some(b));
        }
        assert_eq!(next.next(), None);
        assert_eq!(next.next(), None);
        assert_eq!(
            t.successor_digits().collect::<Vec<_>>(),
            expected.as_bytes()
        );
        match (n.checked_sub(1), t.predecessor_digits()) {
            (None, None) => {}
            (Some(p), Some(mut previous)) => {
                for &b in p.to_string().as_bytes() {
                    assert_eq!(previous.next(), Some(b));
                }
                assert_eq!(previous.next(), None);
                assert_eq!(previous.next(), None);
            }
            _ => panic!("wrong predecessor existence at {n}"),
        }
    }
}

/// Interpretations: INT-038
#[test]
fn source_sized_huge_endpoints_never_expand_to_the_represented_magnitude() {
    let nines = vec![b'9'; 10_000];
    let doc = TmatsDocument::copy_source(&nines).unwrap();
    let t = token(&doc);
    let mut next = t.successor_digits();
    assert_eq!(next.next(), Some(b'1'));
    for _ in 0..10_000 {
        assert_eq!(next.next(), Some(b'0'));
    }
    assert_eq!(next.next(), None);
    let power = std::iter::once(b'1')
        .chain(std::iter::repeat_n(b'0', 10_000))
        .collect::<Vec<_>>();
    let pdoc = TmatsDocument::copy_source(&power).unwrap();
    let pt = token(&pdoc);
    let mut previous = pt.predecessor_digits().unwrap();
    for _ in 0..10_000 {
        assert_eq!(previous.next(), Some(b'9'));
    }
    assert_eq!(previous.next(), None);
    assert_eq!(previous.next(), None);
    assert_eq!(t.raw_bytes(), nines);
    assert_eq!(pt.raw_bytes(), power);
}

/// Interpretations: INT-038
#[test]
fn nonzero_source_offsets_notices_and_aggregate_retention_are_unchanged() {
    let mut budget = ManagedBudget::new(4096);
    // R-x\\TK1-n: 106-24R1 Table 9-4 p.9-48. This selects occurrence x only.
    let doc = TmatsDocument::admit_source(b"R-0\r\n1\\TK1-1:v;", &mut budget).unwrap();
    let span = Span::new(2, 4, doc.source_bytes().len()).unwrap();
    let t = doc.index_token(span).unwrap().unwrap();
    let charge = budget.charged();
    let spelling = t.noncanonical_finding();
    let findings = doc
        .character_findings()
        .map(|f| {
            (
                f.kind(),
                f.field_kind(),
                f.field_span(),
                f.locations().collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(t.successor_digits().collect::<Vec<_>>(), b"2");
    assert_eq!(t.predecessor_digits().unwrap().collect::<Vec<_>>(), b"0");
    assert_eq!(budget.charged(), charge);
    assert_eq!(t.raw_span(), span);
    assert_eq!(t.raw_bytes(), b"0\r\n1");
    assert_eq!(t.raw_bytes().as_ptr(), doc.source_bytes()[2..].as_ptr());
    assert_eq!(t.noncanonical_finding(), spelling);
    assert_eq!(
        doc.character_findings()
            .map(|f| (
                f.kind(),
                f.field_kind(),
                f.field_span(),
                f.locations().collect::<Vec<_>>()
            ))
            .collect::<Vec<_>>(),
        findings
    );
    assert_eq!(doc.source_bytes(), b"R-0\r\n1\\TK1-1:v;");
}

/// Interpretations: INT-038
#[test]
fn endpoint_inverses_preserve_the_original_canonical_identity() {
    for raw in [
        b"000".as_slice(),
        b"0\r9\n9",
        b"1000",
        b"1001",
        b"18446744073709551616",
        b"9999999999999999999999999999999999999999",
    ] {
        let doc = TmatsDocument::copy_source(raw).unwrap();
        let t = token(&doc);
        let canonical = t.canonical_digits().collect::<Vec<_>>();
        let next = t.successor_digits().collect::<Vec<_>>();
        let next_doc = TmatsDocument::copy_source(&next).unwrap();
        assert_eq!(
            token(&next_doc)
                .predecessor_digits()
                .unwrap()
                .collect::<Vec<_>>(),
            canonical
        );
        if let Some(previous) = t.predecessor_digits() {
            let bytes = previous.collect::<Vec<_>>();
            let previous_doc = TmatsDocument::copy_source(&bytes).unwrap();
            assert_eq!(
                token(&previous_doc).successor_digits().collect::<Vec<_>>(),
                canonical
            );
        }
    }
}
