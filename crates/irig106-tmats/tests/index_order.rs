use irig106_tmats::{IndexToken, ManagedBudget, Span, TmatsDocument};
use std::cmp::Ordering::{Equal, Greater, Less};
fn token(doc: &TmatsDocument) -> IndexToken<'_> {
    doc.index_token(Span::new(0, doc.source_bytes().len(), doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}

/// Interpretations: INT-038
#[test]
fn literal_numeric_rank_classes_include_aliases_and_values_above_machine_widths() {
    // Literal mathematical rank classes are independent of the comparator.
    let rows: &[(&[u8], u8)] = &[
        (b"0", 0),
        (b"0000", 0),
        (b"\r0\n", 0),
        (b"1", 1),
        (b"001", 1),
        (b"\t1\0", 1),
        (b"2", 2),
        (b"9", 3),
        (b"10", 4),
        (b"010", 4),
        (b"1\r\n0", 4),
        (b"11", 5),
        (b"99", 6),
        (b"100", 7),
        (b"4294967295", 8),
        (b"4294967296", 9),
        (b"18446744073709551615", 10),
        (b"18446744073709551616", 11),
        (b"0018446744073709551616", 11),
        (b"18446744073709551617", 12),
        (b"1234567890123456789012345678901234567890", 13),
        (b"001234567890123456789012345678901234567890", 13),
        (b"9999999999999999999999999999999999999999", 14),
        (b"10000000000000000000000000000000000000000", 15),
    ];
    for &(left, rank_left) in rows {
        let ld = TmatsDocument::copy_source(left).unwrap();
        let l = token(&ld);
        let notice = l.noncanonical_finding().map(|f| f.span());
        for &(right, rank_right) in rows {
            let rd = TmatsDocument::copy_source(right).unwrap();
            let r = token(&rd);
            assert_eq!(
                l.cmp_numeric(&r),
                rank_left.cmp(&rank_right),
                "{left:?} vs {right:?}"
            );
            assert_eq!(l.cmp_numeric(&r), r.cmp_numeric(&l).reverse());
            assert_eq!(l.cmp_numeric(&r) == Equal, l == r);
            assert_eq!(l.raw_bytes(), left);
            assert_eq!(r.raw_bytes(), right);
            assert_eq!(l.noncanonical_finding().map(|f| f.span()), notice);
        }
    }
}

/// Interpretations: INT-038
#[test]
fn bounded_numeric_oracle_covers_every_pair_without_reusing_string_ordering() {
    let docs = (0_u16..=255)
        .map(|n| TmatsDocument::copy_source(format!("00{n}").as_bytes()).unwrap())
        .collect::<Vec<_>>();
    let tokens = docs.iter().map(token).collect::<Vec<_>>();
    for a in 0_u16..=255 {
        for b in 0_u16..=255 {
            assert_eq!(
                tokens[usize::from(a)].cmp_numeric(&tokens[usize::from(b)]),
                a.cmp(&b)
            );
        }
    }
}

/// Interpretations: INT-036, INT-038
#[test]
fn comparison_keeps_nonzero_source_offsets_raw_borrow_and_spelling_notices() {
    // Syntactic occurrence in R-x\TK1-n, 106-24R1 Table 9-4 p.9-48.
    let raw = b"R-0\r\n1\\TK1-3:v;";
    let doc = TmatsDocument::copy_source(raw).unwrap();
    let t = doc
        .index_token(Span::new(2, 4, raw.len()).unwrap())
        .unwrap()
        .unwrap();
    let one = TmatsDocument::copy_source(b"1").unwrap();
    let one = token(&one);
    let two = TmatsDocument::copy_source(b"2").unwrap();
    let two = token(&two);
    assert_eq!(t.cmp_numeric(&one), Equal);
    assert_eq!(t.cmp_numeric(&two), Less);
    assert_eq!(two.cmp_numeric(&t), Greater);
    assert_eq!(t.raw_bytes(), b"0\r\n1");
    assert_eq!(t.raw_bytes().as_ptr(), doc.source_bytes()[2..].as_ptr());
    assert_eq!(
        t.located_digits().collect::<Vec<_>>(),
        [(2, b'0'), (5, b'1')]
    );
    assert_eq!(
        t.noncanonical_finding().unwrap().span(),
        Span::new(2, 4, raw.len()).unwrap()
    );
    let mut replay = Vec::new();
    doc.write_to(&mut replay).unwrap();
    assert_eq!(replay, raw);
}

/// Interpretations: INT-038
#[test]
fn huge_numeric_magnitude_costs_only_supplied_bytes_and_no_new_retention() {
    let mut budget = ManagedBudget::new(1 << 20);
    let mut high = vec![b'0'; 10_000];
    high[0] = b'1';
    let low = vec![b'9'; 9_999];
    let hd = TmatsDocument::admit_source(&high, &mut budget).unwrap();
    let ld = TmatsDocument::admit_source(&low, &mut budget).unwrap();
    let h = token(&hd);
    let l = token(&ld);
    let before = budget.charged();
    assert!(h.checked_u64().is_none());
    assert!(l.checked_u64().is_none());
    assert_eq!(h.cmp_numeric(&l), Greater);
    assert_eq!(l.cmp_numeric(&h), Less);
    assert_eq!(h.cmp_numeric(&h), Equal);
    assert_eq!(h.raw_bytes().as_ptr(), hd.source_bytes().as_ptr());
    assert_eq!(l.raw_bytes().as_ptr(), ld.source_bytes().as_ptr());
    assert_eq!(h.raw_bytes(), high);
    assert_eq!(l.raw_bytes(), low);
    assert_eq!(budget.charged(), before);
}
