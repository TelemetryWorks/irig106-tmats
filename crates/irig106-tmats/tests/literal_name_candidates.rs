//! Owner Q5 raw-name lookup, without registry or private-name grammar.
use irig106_tmats::{LiteralNameQueryError, ProjectionError, TmatsDocument};

type ExpectedRaw<'a> = (usize, usize, usize, &'a [u8]);

#[test]
fn unknown_vendor_names_keep_all_raw_occurrences_without_a_definition() {
    let source = b";;V-1\\ACME\\SECRET:one;v-1\\acme\\secret:;V-01\\ACME\\SECRET:pad;V-1\\ACME\\SECRET:\xff;COMMENT:V-1\\ACME\\SECRET;V-1\\ACME\\SECRET:one;V-1\\ACME\\SECRET";
    let document = TmatsDocument::copy_source(source).unwrap();
    let expected: [ExpectedRaw<'_>; 4] = [
        (2, 2, 20, b"one"),
        (3, 22, 17, b""),
        (5, 60, 18, b"\xff"),
        (7, 102, 20, b"one"),
    ];
    for _ in 0..2 {
        let mut scan = document
            .literal_name_candidates(b"v-1\\acme\\secret")
            .unwrap();
        assert_eq!(format!("{scan:?}"), "LiteralNameCandidates { .. }");
        for (ordinal, start, len, value) in expected {
            let candidate = scan.next().unwrap();
            assert_eq!(candidate.physical_ordinal(), ordinal);
            assert_eq!(candidate.match_status(), Ok(()));
            let item = candidate.raw_item();
            assert_eq!(item.region().raw_span().start(), start);
            assert_eq!(item.region().raw_span().len(), len);
            assert_eq!(item.raw_bytes(), &source[start..start + len]);
            assert_eq!(item.raw_value(), Some(value));
            assert_eq!(
                item.raw_bytes().as_ptr(),
                document.source_bytes()[start..].as_ptr()
            );
            assert_eq!(
                format!("{candidate:?}"),
                format!(
                    "LiteralNameCandidate {{ physical_ordinal: {ordinal}, raw_span: Span {{ start: {start}, len: {len} }}, matched: true, .. }}"
                )
            );
        }
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
    }
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

#[test]
fn punctuation_star_and_private_path_text_are_literal_not_wildcards() {
    let source = b"odd*:a;ODD*:b;oddXYZ:c;Xodd*:d;odd*X:e;odd*\\child:f;COMMENT:odd*;X-7\\PRIVATE\\Weird-name.01:g;odd *:h;odd*;odd*";
    let document = TmatsDocument::copy_source(source).unwrap();
    let mut scan = document.literal_name_candidates(b"odd*").unwrap();
    for ordinal in [0, 1] {
        let candidate = scan.next().unwrap();
        assert_eq!(candidate.physical_ordinal(), ordinal);
        assert_eq!(candidate.match_status(), Ok(()));
    }
    assert!(scan.next().is_none());
    let mut private = document
        .literal_name_candidates(b"x-7\\private\\weird-name.01")
        .unwrap();
    let candidate = private.next().unwrap();
    assert_eq!(candidate.physical_ordinal(), 7);
    assert_eq!(candidate.raw_item().raw_value(), Some(&b"g"[..]));
    assert!(private.next().is_none());
    let mut spaced = document.literal_name_candidates(b"odd *").unwrap();
    let candidate = spaced.next().unwrap();
    assert_eq!(candidate.physical_ordinal(), 8);
    assert_eq!(candidate.raw_item().raw_value(), Some(&b"h"[..]));
    assert!(spaced.next().is_none());
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn literal_digits_are_not_guessed_to_be_canonical_private_indices() {
    let source = b"R-01\\TK1-003:a;R-1\\TK1-3:b;r-01\\tk1-003:c;";
    let document = TmatsDocument::copy_source(source).unwrap();
    for (query, ordinals) in [
        (&b"r-01\\tk1-003"[..], &b"\0\x02"[..]),
        (&b"R-1\\TK1-3"[..], &b"\x01"[..]),
    ] {
        let candidates: Vec<_> = document.literal_name_candidates(query).unwrap().collect();
        assert_eq!(candidates.len(), ordinals.len());
        for (candidate, &ordinal) in candidates.iter().zip(ordinals) {
            assert_eq!(candidate.physical_ordinal(), usize::from(ordinal));
            assert_eq!(candidate.match_status(), Ok(()));
        }
    }
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn approved_projection_on_both_names_keeps_raw_spaces_controls_and_findings() {
    let source = b" V-1\\ACME\\SE\tCRET : a \0b;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let mut scan = document
        .literal_name_candidates(b" \tv-1\\ac\r\nme\\secret\0 ")
        .unwrap();
    let candidate = scan.next().unwrap();
    assert_eq!(candidate.match_status(), Ok(()));
    assert_eq!(
        candidate.raw_item().raw_code_name(),
        Some(&b" V-1\\ACME\\SE\tCRET "[..])
    );
    assert_eq!(candidate.raw_item().raw_value(), Some(&b" a \0b"[..]));
    assert!(scan.next().is_none());
    assert!(document.character_findings().count() > 0);
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn errors_are_located_scan_diagnostics_not_successful_empty_results() {
    let source = b"T-1\\T\xffK1-3:v;V-1\\ABC\\CUSTOM:a;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let mut scan = document
        .literal_name_candidates(b"v-1\\abc\\custom")
        .unwrap();
    let failed = scan.next().unwrap();
    assert_eq!(failed.physical_ordinal(), 0);
    assert_eq!(failed.raw_item().raw_bytes(), &source[..13]);
    match failed.match_status().unwrap_err() {
        ProjectionError::NonAsciiByte(span) => {
            assert_eq!((span.start(), span.len()), (5, 1));
        }
        error => panic!("unexpected scan error {error:?}"),
    }
    let matched = scan.next().unwrap();
    assert_eq!(matched.physical_ordinal(), 1);
    assert_eq!(matched.match_status(), Ok(()));
    assert_eq!(matched.raw_item().raw_value(), Some(&b"a"[..]));
    assert!(scan.next().is_none());
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn document_and_query_encoding_refusals_keep_their_context() {
    let document = TmatsDocument::copy_source(b"odd*:a;").unwrap();
    for query in [&b"\xff"[..], &b"\xc3\xa9"[..]] {
        match document.literal_name_candidates(query).unwrap_err() {
            LiteralNameQueryError::Query(ProjectionError::NonAsciiByte(span)) => {
                assert_eq!((span.start(), span.len()), (0, 1));
            }
            error => panic!("unexpected query error {error:?}"),
        }
    }
    match document
        .literal_name_candidates(b"\xef\xbb\xbfodd*")
        .unwrap_err()
    {
        LiteralNameQueryError::Query(ProjectionError::UnsupportedLeadingMarker(marker)) => {
            assert_eq!((marker.span().start(), marker.span().len()), (0, 3));
        }
        error => panic!("unexpected query marker error {error:?}"),
    }
    for source in [&b"\xef\xbb\xbf"[..], &b"\xff\xfeodd*:a;"[..]] {
        let marked = TmatsDocument::copy_source(source).unwrap();
        let error = marked.literal_name_candidates(b"odd*").unwrap_err();
        match error {
            LiteralNameQueryError::DocumentEncodingMarker(marker) => {
                assert_eq!(marker.span().start(), 0);
                assert_eq!(marker.span().len(), if source[0] == 0xef { 3 } else { 2 });
            }
            error => panic!("unexpected document marker error {error:?}"),
        }
        assert_eq!(marked.source_bytes(), source);
    }
    assert_eq!(document.source_bytes(), b"odd*:a;");
}

#[test]
fn empty_name_empty_value_absence_and_document_scope_stay_distinct() {
    let document = TmatsDocument::copy_source(b":v; \r\n :;X:;BROKEN;:cut").unwrap();
    for query in [&b""[..], &b" \t\r\n"[..]] {
        let mut scan = document.literal_name_candidates(query).unwrap();
        for (ordinal, value) in [(0, &b"v"[..]), (1, &b""[..])] {
            let candidate = scan.next().unwrap();
            assert_eq!(candidate.physical_ordinal(), ordinal);
            assert_eq!(candidate.raw_item().raw_value(), Some(value));
            assert_eq!(candidate.match_status(), Ok(()));
        }
        assert!(scan.next().is_none());
    }
    assert!(document.framing_findings().count() > 0); // No validity upgrade.
    assert_eq!(
        document.literal_name_candidates(b"absent").unwrap().count(),
        0
    );
    let other = TmatsDocument::copy_source(b"absent:yes;").unwrap();
    let candidate = other
        .literal_name_candidates(b"absent")
        .unwrap()
        .next()
        .unwrap();
    assert_eq!(candidate.physical_ordinal(), 0);
    assert_eq!(candidate.raw_item().raw_value(), Some(&b"yes"[..]));
    assert_eq!(
        document.literal_name_candidates(b"absent").unwrap().count(),
        0
    );
}
