//! Standard-derived byte fixtures, not real recorder/flight data.
//!
//! Source: IRIG 106-24R1 Chapter 9, January 2025, archived Chapter9.pdf:
//! <https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf>
//! SHA-256: dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb.
//! Each test cites the printed page and example/table row it uses. Spans and
//! bytes below are independent literal oracles, never detector/parser output.
//!
//! These exercise EXISTING public framing, projection, explicit-pattern match,
//! raw lookup and replay APIs. They neither implement nor assert any result
//! from the owner-pending suspect-delimiter diagnostic, semantic validation,
//! derived-expression evaluation or registry activation. Zero framing findings
//! means only that these literal regions have name/colon/value/semicolon form.

use irig106_tmats::{
    Group, NamePartPattern, NamePattern, Span, TmatsDocument, eq_ascii_case_insensitive,
};

fn span(start: usize, len: usize, extent: usize) -> Span {
    Span::new(start, len, extent).unwrap()
}

fn exact_replay(document: &TmatsDocument, expected: &[u8]) {
    let pointer = document.source_bytes().as_ptr();
    let storage = document.storage_inventory();
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, expected);
    assert_eq!(document.source_bytes(), expected);
    assert_eq!(document.source_bytes().as_ptr(), pointer);
    let after = document.storage_inventory();
    assert_eq!(after.source_len(), storage.source_len());
    assert_eq!(after.source_capacity(), storage.source_capacity());
    assert_eq!(after.region_count(), storage.region_count());
    assert_eq!(after.region_capacity(), storage.region_capacity());
}

fn one_item(
    source: &[u8],
    name: &[u8],
    value: &[u8],
    delimiter: usize,
    extent: usize,
) -> TmatsDocument {
    assert_eq!(source.len(), extent);
    let document = TmatsDocument::copy_source(source).unwrap();
    // Check both fresh framing and retained item views against literal bounds.
    let mut frames = document.framed_regions();
    let frame = frames.next().unwrap();
    assert_eq!(frame.raw_span(), span(0, extent, extent));
    assert_eq!(frame.code_name_span(), Some(span(0, delimiter, extent)));
    assert_eq!(frame.colon_span(), Some(span(delimiter, 1, extent)));
    assert_eq!(
        frame.value_span(),
        Some(span(delimiter + 1, extent - delimiter - 2, extent))
    );
    assert_eq!(frame.semicolon_span(), Some(span(extent - 1, 1, extent)));
    assert!(frames.next().is_none());
    assert!(frames.next().is_none());
    let mut items = document.raw_items();
    let item = items.next().unwrap();
    assert_eq!(item.region(), frame);
    assert_eq!(item.raw_bytes(), source);
    assert_eq!(item.raw_code_name(), Some(name));
    assert_eq!(item.raw_value(), Some(value));
    assert!(items.next().is_none());
    assert!(items.next().is_none());
    assert_eq!(document.framing_findings().count(), 0);
    exact_replay(&document, source);
    document
}

/// Literal isolated attribute: Appendix 9-E §E.9(c), p.E-12, formula-style
/// block's C-6 DCN row (PDF page 248). Definition: Table 9-11, MEASUREMENT NAME,
/// C-d\DCN, p.9-158. No surrounding annotated prose is a TMATS fixture here.
/// Requirements: L3-READ-008
#[test]
fn code_name_blanks_do_not_change_raw_comparison() {
    let source = br"C-6\DCN :DMC;";
    let document = one_item(source, br"C-6\DCN ", b"DMC", 8, 13);
    let name = document.code_name_projection(span(0, 8, 13)).unwrap();
    assert_eq!(name.raw_span(), span(0, 8, 13));
    assert_eq!(name.raw_bytes(), br"C-6\DCN ");
    assert_eq!(
        name.located_bytes().collect::<Vec<_>>(),
        [
            (0, b'C'),
            (1, b'-'),
            (2, b'6'),
            (3, b'\\'),
            (4, b'D'),
            (5, b'C'),
            (6, b'N')
        ]
    );
    let projected: Vec<_> = name.located_bytes().map(|(_, byte)| byte).collect();
    assert!(eq_ascii_case_insensitive(&projected, br"c-6\dcn"));
    // The raw comparison helper folds ASCII case, never trims a caller's bytes.
    assert!(!eq_ascii_case_insensitive(name.raw_bytes(), br"C-6\DCN"));
    assert!(eq_ascii_case_insensitive(name.raw_bytes(), br"c-6\dcn "));
    let parts = [NamePartPattern::new(b"DCN", 0).unwrap()];
    let pattern = NamePattern::new(Group::C, true, &parts).unwrap();
    let item = document.raw_items().next().unwrap();
    let matched = item.match_name(&pattern).unwrap().unwrap();
    assert_eq!(matched.occurrence().unwrap().raw_bytes(), b"6");
    assert_eq!(matched.segments()[0].literal().raw_bytes(), b"DCN");
    exact_replay(&document, source);
}

/// Literal expression: Appendix 9-E §E.6.b item h, p.E-4 (PDF page 240).
/// Synthetic C-1 DPA wrapper: Table 9-11 ALGORITHM, C-d\DPA, p.9-167.
/// §9.4.2 p.9-2: the first colon names the value; the inner colon is data.
#[test]
fn e6b_expression_colon_and_intentional_spaces_remain_value_bytes() {
    let source = br"C-1\DPA:A<B || B<<C ? D : E;";
    let document = one_item(source, br"C-1\DPA", b"A<B || B<<C ? D : E", 7, 28);
    assert_eq!(document.raw_bytes(span(24, 1, 28)), Some(&b":"[..]));
    let value = document.text_value_projection(span(8, 19, 28)).unwrap();
    assert_eq!(
        value.located_bytes().map(|(_, b)| b).collect::<Vec<_>>(),
        b"A<B || B<<C ? D : E"
    );
    exact_replay(&document, source);
}

/// Synthetic short ternary from the L1-READ-007/ADR-0026 negative example;
/// not a verbatim standard record. Basis: Appendix 9-E §E.6.b item h p.E-4,
/// Table 9-11 ALGORITHM C-d\DPA p.9-167, and §9.4.2 p.9-2 literal delimiters.
#[test]
fn short_ternary_value_colon_does_not_split_an_attribute() {
    let source = br"C-1\DPA:A?B:C;";
    let document = one_item(source, br"C-1\DPA", b"A?B:C", 7, 14);
    assert_eq!(document.raw_bytes(span(11, 1, 14)), Some(&b":"[..]));
    exact_replay(&document, source);
}

/// Synthetic nested ternary derived from the same E.6.b p.E-4 item h syntax;
/// C-d\DPA is Table 9-11 ALGORITHM p.9-167; §9.4.2 p.9-2 fixes framing.
/// The library does not evaluate the expression or implement the new warning.
#[test]
fn nested_ternary_colons_remain_in_one_literal_value() {
    let source = br"C-1\DPA:A ? B : C ? D : E;";
    let document = one_item(source, br"C-1\DPA", b"A ? B : C ? D : E", 7, 26);
    assert_eq!(document.raw_bytes(span(14, 1, 26)), Some(&b":"[..]));
    assert_eq!(document.raw_bytes(span(22, 1, 26)), Some(&b":"[..]));
    assert_eq!(document.raw_bytes(span(15, 7, 26)), Some(&b" C ? D "[..]));
    exact_replay(&document, source);
}

/// Synthetic COMMENT wrapper around the E.9(c) p.E-12 C-6 DCN spelling.
/// §9.4.2 pp.9-2/9-3: literal colon/semicolon framing and standalone COMMENT;
/// Table 9-11 MEASUREMENT NAME C-d\DCN p.9-158 supplies the following name.
/// The selected [11,19) interval is a fixture coordinate, not a detector result.
#[test]
fn e9c_name_looking_value_stays_one_comment_with_raw_evidence() {
    let source = br"COMMENT:a: C-6\DCN :DMC;";
    let document = one_item(source, b"COMMENT", br"a: C-6\DCN :DMC", 7, 24);
    assert_eq!(document.raw_bytes(span(9, 1, 24)), Some(&b":"[..]));
    assert_eq!(document.raw_bytes(span(19, 1, 24)), Some(&b":"[..]));
    let evidence = document.code_name_projection(span(11, 8, 24)).unwrap();
    assert_eq!(evidence.raw_bytes(), br"C-6\DCN ");
    assert_eq!(
        evidence.located_bytes().collect::<Vec<_>>(),
        [
            (11, b'C'),
            (12, b'-'),
            (13, b'6'),
            (14, b'\\'),
            (15, b'D'),
            (16, b'C'),
            (17, b'N')
        ]
    );
    assert_eq!(document.raw_bytes(span(18, 1, 24)), Some(&b" "[..]));
    // Code-looking value text must never become an invented lookup item.
    assert!(
        document
            .literal_name_candidates(br"C-6\DCN")
            .unwrap()
            .next()
            .is_none()
    );
    let mut comments = document.literal_name_candidates(b"comment").unwrap();
    assert_eq!(comments.next().unwrap().raw_item().raw_bytes(), source);
    assert!(comments.next().is_none());
    exact_replay(&document, source);
}

/// Literal isolated chain: Appendix 9-C p.C-8 (PDF page 208), first D-1
/// measurement's NUMBER OF MEASUREMENT LOCATIONS / NUMBER OF FRAGMENTS /
/// WORD POSITION line. Definition rows: Table 9-7 p.9-117. This nonconforming
/// excerpt is NOT repaired or presented as a real recording/conforming setup.
#[test]
fn c8_colon_ended_chain_remains_one_original_attribute() {
    let source = br"D-1\MML\N-1-1:2: D-1\MNF\N-1-1-1:1: D-1\WP-1-1-1-1:14;";
    let document = one_item(
        source,
        br"D-1\MML\N-1-1",
        br"2: D-1\MNF\N-1-1-1:1: D-1\WP-1-1-1-1:14",
        13,
        54,
    );
    for raw_colon in [15, 32, 34, 50] {
        assert_eq!(document.raw_bytes(span(raw_colon, 1, 54)), Some(&b":"[..]));
    }
    for hidden in [&br"D-1\MNF\N-1-1-1"[..], &br"D-1\WP-1-1-1-1"[..]] {
        assert!(
            document
                .literal_name_candidates(hidden)
                .unwrap()
                .next()
                .is_none()
        );
    }
    exact_replay(&document, source);
}

/// Three literal DATA SOURCE ID attributes printed in §9.4.2 p.9-2
/// (PDF page 8); definition row DATA SOURCE ID, G\DSI-n: Table 9-2 p.9-11. Synthetic layout:
/// concatenate the three example lines without PDF indentation/newlines.
/// Tests raw order, spelling and explicit lookup, not source-ID usability.
#[test]
fn logical_format_example_keeps_all_indexed_attributes_in_order() {
    let source = br"G\DSI-1:Aircraft;G\DSI-2:Missile;G\DSI-3:Target;";
    let document = TmatsDocument::copy_source(source).unwrap();
    assert_eq!(source.len(), 48);
    let expected: [(usize, usize, &[u8], &[u8]); 3] = [
        (0, 17, br"G\DSI-1", b"Aircraft"),
        (17, 16, br"G\DSI-2", b"Missile"),
        (33, 15, br"G\DSI-3", b"Target"),
    ];
    let items: Vec<_> = document.raw_items().collect();
    assert_eq!(items.len(), 3);
    for (item, (start, len, name, value)) in items.iter().zip(expected) {
        let frame = item.region();
        assert_eq!(frame.raw_span(), span(start, len, 48));
        assert_eq!(frame.code_name_span(), Some(span(start, 7, 48)));
        assert_eq!(frame.colon_span(), Some(span(start + 7, 1, 48)));
        assert_eq!(frame.value_span(), Some(span(start + 8, len - 9, 48)));
        assert_eq!(frame.semicolon_span(), Some(span(start + len - 1, 1, 48)));
        assert_eq!(item.raw_code_name(), Some(name));
        assert_eq!(item.raw_value(), Some(value));
    }
    let mut matches = document.literal_name_candidates(br"g\dsi-2").unwrap();
    let found = matches.next().unwrap();
    assert_eq!(found.physical_ordinal(), 1);
    assert_eq!(found.raw_item().raw_value(), Some(&b"Missile"[..]));
    assert!(matches.next().is_none());
    assert_eq!(document.framing_findings().count(), 0);
    exact_replay(&document, source);
}

/// Synthetic permutation of the same three §9.4.2 p.9-2 example lines;
/// Table 9-2 DATA SOURCE ID G\DSI-n p.9-11. Section 9.4.2 explicitly
/// permits any attribute order. This is not a verbatim file from the PDF.
#[test]
fn logical_format_example_permutation_does_not_sort_source_items() {
    let source = br"G\DSI-3:Target;G\DSI-1:Aircraft;G\DSI-2:Missile;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let expected: [(usize, usize, &[u8], &[u8]); 3] = [
        (0, 15, br"G\DSI-3", b"Target"),
        (15, 17, br"G\DSI-1", b"Aircraft"),
        (32, 16, br"G\DSI-2", b"Missile"),
    ];
    let items: Vec<_> = document.raw_items().collect();
    assert_eq!(items.len(), 3);
    for (item, (start, len, name, value)) in items.iter().zip(expected) {
        assert_eq!(item.region().raw_span(), span(start, len, 48));
        assert_eq!(item.raw_code_name(), Some(name));
        assert_eq!(item.raw_value(), Some(value));
    }
    let mut matches = document.literal_name_candidates(br"g\dsi-2").unwrap();
    let found = matches.next().unwrap();
    assert_eq!(found.physical_ordinal(), 2);
    assert_eq!(found.raw_item().raw_value(), Some(&b"Missile"[..]));
    assert!(matches.next().is_none());
    exact_replay(&document, source);
}
