//! Borrowed physical views; canonical parsed metadata and keys remain future work.

use std::borrow::Cow;

use irig106_tmats::{Span, TmatsDocument, eq_ascii_case_insensitive};

fn replay(document: &TmatsDocument, expected: &[u8]) {
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, expected);
    assert_eq!(document.source_bytes(), expected);
}

// READ-003 prerequisite: no stored parsed item/key/index sequence is claimed.
/// Interpretations: INT-035
#[test]
fn raw_items_retain_duplicate_and_malformed_candidates_in_order() {
    let source = b"R-1\\ID:a;r-1\\id:b;X:v;X:v;BROKEN;:;\r\n;cut";
    let document = TmatsDocument::copy_source(source).unwrap();
    let items: Vec<_> = document.raw_items().collect();
    let expected: &[&[u8]] = &[
        b"R-1\\ID:a;",
        b"r-1\\id:b;",
        b"X:v;",
        b"X:v;",
        b"BROKEN;",
        b":;",
        b"\r\n;",
        b"cut",
    ];
    let bounds = [
        (0, 9),
        (9, 9),
        (18, 4),
        (22, 4),
        (26, 7),
        (33, 2),
        (35, 3),
        (38, 3),
    ];
    assert_eq!(items.len(), expected.len());
    for ((item, &bytes), (start, len)) in items.iter().zip(expected).zip(bounds) {
        assert_eq!(item.raw_bytes(), bytes);
        assert_eq!(item.region().raw_span(), Span::new(start, len, 41).unwrap());
        assert_eq!(
            item.raw_bytes().as_ptr(),
            document.source_bytes()[start..].as_ptr()
        );
    }
    assert!(eq_ascii_case_insensitive(
        items[0].raw_code_name().unwrap(),
        items[1].raw_code_name().unwrap()
    ));
    assert_ne!(items[0].raw_value(), items[1].raw_value());
    assert_eq!(items[2].raw_bytes(), items[3].raw_bytes());
    assert!(items[4].raw_code_name().is_none());
    assert!(items[4].raw_value().is_none());
    assert_eq!(items[5].raw_code_name(), Some(&b""[..]));
    assert_eq!(items[5].raw_value(), Some(&b""[..]));
    assert!(items[6].raw_value().is_none());
    assert!(items[7].raw_code_name().is_none());
    assert!(items[7].raw_value().is_none());
    replay(&document, source);
}

/// Requirements: L3-READ-002
/// Interpretations: INT-035
#[test]
fn decoded_field_views_keep_absent_and_empty_distinct() {
    let source = b";:;X:;G\\SHA:2-cut";
    let document = TmatsDocument::copy_source(source).unwrap();
    let items: Vec<_> = document.raw_items().collect();
    assert_eq!(items.len(), 4);
    for index in [0, 3] {
        assert!(items[index].raw_code_name().is_none());
        assert!(items[index].raw_value().is_none());
        assert!(items[index].code_name_as_str_lossy().is_none());
        assert!(items[index].value_as_str_lossy().is_none());
        assert!(items[index].code_name_as_latin1().is_none());
        assert!(items[index].value_as_latin1().is_none());
    }
    for index in [1, 2] {
        assert_eq!(items[index].raw_value(), Some(&b""[..]));
        assert_eq!(items[index].value_as_str_lossy().unwrap(), "");
        assert_eq!(items[index].value_as_latin1().unwrap(), "");
    }
    replay(&document, source);
}

/// Requirements: L3-READ-002
#[test]
fn name_display_preserves_edge_spaces_and_controls() {
    let source = b" \tCOMMENT\r\n :v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().next().unwrap();
    assert_eq!(item.raw_code_name(), Some(&b" \tCOMMENT\r\n "[..]));
    assert_eq!(item.code_name_as_str_lossy().unwrap(), " \tCOMMENT\r\n ");
    assert_eq!(item.code_name_as_latin1().unwrap(), " \tCOMMENT\r\n ");
    replay(&document, source);
}

/// Requirements: L3-READ-002
/// Interpretations: INT-037
#[test]
fn explicit_decoding_never_upgrades_semantic_projection() {
    let source = b"\xff:\0\xff\xc3(;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().next().unwrap();
    assert_eq!(item.raw_code_name(), Some(&b"\xff"[..]));
    assert_eq!(item.code_name_as_str_lossy().unwrap(), "\u{fffd}");
    assert_eq!(item.code_name_as_latin1().unwrap(), "\u{ff}");
    assert_eq!(item.value_as_str_lossy().unwrap(), "\0\u{fffd}\u{fffd}(");
    assert_eq!(item.value_as_latin1().unwrap(), "\0\u{ff}\u{c3}(");
    assert!(
        document
            .code_name_projection(item.region().code_name_span().unwrap())
            .is_err()
    );
    assert!(
        document
            .text_value_projection(item.region().value_span().unwrap())
            .is_err()
    );
    replay(&document, source);
    let source = b"X:\xc3\xa9;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().next().unwrap();
    let view = item.value_as_str_lossy().unwrap();
    assert!(matches!(&view, Cow::Borrowed(_)));
    assert_eq!(view, "\u{e9}");
    assert_eq!(item.value_as_latin1().unwrap(), "\u{c3}\u{a9}");
    assert_eq!(item.raw_value(), Some(&b"\xc3\xa9"[..]));
    assert!(
        document
            .text_value_projection(item.region().value_span().unwrap())
            .is_err()
    );
    replay(&document, source);
}

/// Requirements: L3-READ-002
/// Interpretations: INT-037
#[test]
fn marker_blocks_meaning_but_not_requested_raw_display() {
    let source = b"\xef\xbb\xbfX:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().next().unwrap();
    assert_eq!(item.raw_code_name(), Some(&b"\xef\xbb\xbfX"[..]));
    assert_eq!(item.code_name_as_str_lossy().unwrap(), "\u{feff}X");
    assert_eq!(item.code_name_as_latin1().unwrap(), "\u{ef}\u{bb}\u{bf}X");
    assert_eq!(item.value_as_str_lossy().unwrap(), "v");
    assert!(document.check_leading_encoding_marker().is_err());
    assert!(
        document
            .text_value_projection(item.region().value_span().unwrap())
            .is_err()
    );
    replay(&document, source);
}

/// Requirements: L3-READ-002
#[test]
fn latin1_is_an_explicit_one_to_one_byte_display() {
    for byte in 0..=u8::MAX {
        if byte == b';' {
            continue;
        } // A real terminator is not field content.
        let source = [b'X', b':', byte, b';'];
        let document = TmatsDocument::copy_source(&source).unwrap();
        let item = document.raw_items().next().unwrap();
        assert_eq!(item.raw_value(), Some(&[byte][..]));
        assert_eq!(
            item.raw_value().unwrap().as_ptr(),
            document.source_bytes()[2..].as_ptr()
        );
        let decoded = item.value_as_latin1().unwrap();
        let mut characters = decoded.chars();
        assert_eq!(characters.next().unwrap() as u32, u32::from(byte));
        assert!(characters.next().is_none());
        replay(&document, &source);
    }
}

/// Interpretations: INT-035
#[test]
fn raw_item_views_partition_generated_bytes_and_stay_exhausted() {
    let alphabet = [0, 127, 255, b'A', b':', b';', b'\n'];
    for len in 0..=4 {
        for mut word in 0..7_usize.pow(len) {
            let mut source = Vec::new();
            for _ in 0..len {
                source.push(alphabet[word % 7]);
                word /= 7;
            }
            let document = TmatsDocument::copy_source(&source).unwrap();
            let expected: Vec<_> = source.split_inclusive(|&b| b == b';').collect();
            let mut items = document.raw_items();
            let mut reconstructed = Vec::new();
            for raw in expected {
                let item = items.next().unwrap();
                assert_eq!(item.raw_bytes(), raw);
                reconstructed.extend_from_slice(item.raw_bytes());
            }
            assert!(items.next().is_none());
            assert!(items.next().is_none());
            assert_eq!(reconstructed, source);
            replay(&document, &source);
        }
    }
}
