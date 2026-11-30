//! Located diagnostic name bytes only; no parsed key or scoped presence.
use irig106_tmats::{ProjectionError, Span, TmatsDocument};
const OMITTED: &[u8] = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";

/// Interpretations: INT-036, INT-037, INT-042
#[test]
fn diagnostic_name_keeps_damage_locations_and_never_unlocks_semantic_projection() {
    let source = b" \t\xff ID \x80\r :v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let span = Span::new(0, 10, 13).unwrap();
    // The view outlives the temporary RawItem, while borrowing its document.
    let view = {
        let item = document.raw_items().next().unwrap();
        item.diagnostic_code_name_projection().unwrap().unwrap()
    };
    assert_eq!(view.raw_span(), span);
    assert_eq!(view.raw_bytes(), b" \t\xff ID \x80\r ");
    assert_eq!(view.raw_bytes().as_ptr(), document.source_bytes().as_ptr());
    let expected = [
        (2, 0xff),
        (3, b' '),
        (4, b'I'),
        (5, b'D'),
        (6, b' '),
        (7, 0x80),
    ];
    assert_eq!(view.located_bytes().collect::<Vec<_>>(), expected);
    assert_eq!(view.located_bytes().collect::<Vec<_>>(), expected);
    assert_eq!(
        format!("{view:?}"),
        "DiagnosticNameProjection { raw_span: Span { start: 0, len: 10 }, window_start: 2, window_len: 6 }"
    );
    assert!(
        matches!(document.code_name_projection(span),Err(ProjectionError::NonAsciiByte(found)) if found==Span::new(2,1,13).unwrap())
    );
    let runs = document.non_ascii_findings().collect::<Vec<_>>();
    assert_eq!(runs.len(), 2);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Interpretations: INT-036, INT-042
#[test]
fn all_field_safe_bytes_keep_original_coordinates_and_only_controls_are_omitted() {
    for byte in 0..=u8::MAX {
        // ':' and ';' are framing syntax, not bytes within this name fixture.
        if b":;".contains(&byte) {
            continue;
        }
        let source = [b' ', b'\t', b'A', byte, b'B', b'\r', b' ', b':', b'v', b';'];
        let document = TmatsDocument::copy_source(&source).unwrap();
        let item = document.raw_items().next().unwrap();
        let view = item.diagnostic_code_name_projection().unwrap().unwrap();
        let mut expected = vec![(2, b'A')];
        if !OMITTED.contains(&byte) {
            expected.push((3, byte));
        }
        expected.push((4, b'B'));
        assert_eq!(
            view.located_bytes().collect::<Vec<_>>(),
            expected,
            "byte {byte}"
        );
        assert_eq!(view.raw_bytes(), &source[..7]);
        assert_eq!(view.raw_bytes().as_ptr(), document.source_bytes().as_ptr());
        assert_eq!(document.source_bytes(), source);
    }
}

/// Interpretations: INT-035, INT-036
#[test]
fn raw_only_regions_have_no_fabricated_name_and_present_empty_stays_present() {
    let document = TmatsDocument::copy_source(b"BROKEN;X:v;EOF").unwrap();
    let mut items = document.raw_items();
    assert!(
        items
            .next()
            .unwrap()
            .diagnostic_code_name_projection()
            .unwrap()
            .is_none()
    );
    assert!(
        items
            .next()
            .unwrap()
            .diagnostic_code_name_projection()
            .unwrap()
            .is_some()
    );
    assert!(
        items
            .next()
            .unwrap()
            .diagnostic_code_name_projection()
            .unwrap()
            .is_none()
    );
    for source in [b":v;".as_slice(), b" \t\r\0 :v;"] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().next().unwrap();
        let view = item.diagnostic_code_name_projection().unwrap().unwrap();
        assert_eq!(view.raw_span(), item.region().code_name_span().unwrap());
        assert_eq!(view.located_bytes().next(), None);
        assert_eq!(document.source_bytes(), source);
    }
}

/// Interpretations: INT-037
#[test]
fn whole_document_marker_guard_precedes_field_selection_and_omission() {
    for (marker, len) in [
        (b"\xef\xbb\xbf".as_slice(), 3),
        (b"\xfe\xff", 2),
        (b"\xff\xfe", 2),
        (b"\0\0\xfe\xff", 4),
        (b"\xff\xfe\0\0", 2),
    ] {
        for suffix in [b"X:v;ID:v;".as_slice(), b""] {
            let source = [marker, suffix].concat();
            let document = TmatsDocument::copy_source(&source).unwrap();
            for item in document.raw_items() {
                assert!(
                    matches!(item.diagnostic_code_name_projection(),Err(ProjectionError::UnsupportedLeadingMarker(found)) if found.span()==Span::new(0,len,source.len()).unwrap())
                );
            }
            assert_eq!(document.source_bytes(), source);
        }
    }
    let source = b" \xef\xbb\xbfX:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().next().unwrap();
    assert_eq!(
        item.diagnostic_code_name_projection()
            .unwrap()
            .unwrap()
            .located_bytes()
            .map(|(_, b)| b)
            .collect::<Vec<_>>(),
        b"\xef\xbb\xbfX"
    );
}

/// Interpretations: INT-036, INT-037, INT-042
#[test]
fn later_names_use_absolute_source_offsets_after_omission() {
    let source = b"COMMENT:x; \tI\xff\rD :v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().nth(1).unwrap();
    let view = item.diagnostic_code_name_projection().unwrap().unwrap();
    let span = Span::new(10, 7, 20).unwrap();
    assert_eq!(view.raw_span(), span);
    assert_eq!(view.raw_bytes(), b" \tI\xff\rD ");
    assert_eq!(
        view.raw_bytes().as_ptr(),
        document.source_bytes()[10..].as_ptr()
    );
    assert_eq!(
        view.located_bytes().collect::<Vec<_>>(),
        [(12, b'I'), (13, 0xff), (15, b'D')]
    );
    assert!(
        matches!(document.code_name_projection(span), Err(ProjectionError::NonAsciiByte(found)) if found==Span::new(13,1,20).unwrap())
    );
    assert_eq!(document.source_bytes(), source);
}
