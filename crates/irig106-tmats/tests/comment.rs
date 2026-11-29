//! Whole-name recognition: 106-24R1 Ch9 section 9.4.2, p. 9-3 (COMMENT).

use irig106_tmats::{ProjectionError, Span, TmatsDocument};

fn check(source: &[u8], expected: bool) {
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().next().unwrap();
    let before = item.raw_code_name().map(<[u8]>::to_vec);
    assert_eq!(item.is_standalone_comment(), Ok(expected));
    assert_eq!(item.raw_code_name(), before.as_deref());
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Requirements: L3-READ-019
#[test]
fn comment_is_a_whole_name() {
    for source in [
        &b"comment:v;"[..],
        b"COMMENT:;",
        b"COMMENT:a:b;",
        b"COMMENT:a\r\nb;",
    ] {
        check(source, true);
    }
    for source in [
        &b"COMMENT-1:v;"[..],
        b"COMMENT\\X:v;",
        b"X\\COMMENT:v;",
        b"COMMENTS:v;",
        b"COM MENT:v;",
        b"COM:v;",
        b":COMMENT;",
        b"X:COMMENT;",
        b"COMMENT;",
        b"COMMENT:v",
        b";",
    ] {
        check(source, false);
    }
}

/// Requirements: L3-READ-019
/// Interpretations: INT-035
#[test]
fn bare_eof_suffix_never_fabricates_a_comment_name() {
    for source in [&b"X:v;COMMENT"[..], b" COMMENT "] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().last().unwrap();
        assert!(item.raw_code_name().is_none());
        assert!(item.region().code_name_span().is_none());
        assert_eq!(item.is_standalone_comment(), Ok(false));
        let mut replay = Vec::new();
        document.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
}

/// Requirements: L3-READ-019
/// Interpretations: INT-039
#[test]
fn group_com_is_not_standalone_comment() {
    // INT-039: group \COM is single-entry, distinct from standalone COMMENT.
    for source in [&b"G\\COM:x;"[..], b"R-1\\COM:x;", b"g\\com:x;"] {
        check(source, false);
    }
}

/// Requirements: L3-READ-019
#[test]
fn comment_all_ascii_case_spellings_match() {
    // Independent literal alternatives, not the implementation's case-fold helper.
    for mask in 0..128 {
        let mut source = Vec::new();
        for (index, &(upper, lower)) in [
            (b'C', b'c'),
            (b'O', b'o'),
            (b'M', b'm'),
            (b'M', b'm'),
            (b'E', b'e'),
            (b'N', b'n'),
            (b'T', b't'),
        ]
        .iter()
        .enumerate()
        {
            source.push(if mask & (1 << index) == 0 {
                upper
            } else {
                lower
            });
        }
        source.extend_from_slice(b":v;");
        check(&source, true);
    }
}

/// Requirements: L3-READ-019
/// Interpretations: INT-036
#[test]
fn comment_uses_name_projection_without_changing_raw_display() {
    check(b" \tCO\r\nMMENT\0 :v;", true);
    // Each INT-036 control at every name boundary is omitted, not replaced by SP.
    let controls = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 127,
    ];
    for control in controls {
        for position in 0..=7 {
            let mut source = b"COMMENT".to_vec();
            source.insert(position, control);
            source.extend_from_slice(b":v;");
            check(&source, true);
        }
    }
    let document = TmatsDocument::copy_source(b"CO\r\nMMENT:v;COMMENT:v;").unwrap();
    let items: Vec<_> = document.raw_items().collect();
    assert_eq!(items.len(), 2);
    assert!(
        items
            .iter()
            .all(|item| item.is_standalone_comment() == Ok(true))
    );
    assert_eq!(items[0].code_name_as_str_lossy().unwrap(), "CO\r\nMMENT");
    let notices: Vec<_> = document.character_findings().collect();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].span(), Span::new(2, 2, 22).unwrap());
}

/// Requirements: L3-READ-019
/// Interpretations: INT-037
#[test]
fn comment_recognition_keeps_encoding_guards() {
    // Every high byte in an otherwise exact name refuses; none is case-folded away.
    for byte in 128..=255 {
        let source = [
            b'C', b'O', byte, b'M', b'M', b'E', b'N', b'T', b':', b'v', b';',
        ];
        let document = TmatsDocument::copy_source(&source).unwrap();
        let item = document.raw_items().next().unwrap();
        assert_eq!(
            item.is_standalone_comment(),
            Err(ProjectionError::NonAsciiByte(
                Span::new(2, 1, source.len()).unwrap()
            ))
        );
    }
    for marker in [
        &b"\xef\xbb\xbf"[..],
        b"\xfe\xff",
        b"\xff\xfe",
        b"\0\0\xfe\xff",
    ] {
        let mut source = marker.to_vec();
        source.extend_from_slice(b"X:v;COMMENT:v;");
        let document = TmatsDocument::copy_source(&source).unwrap();
        let item = document.raw_items().nth(1).unwrap();
        assert!(matches!(
            item.is_standalone_comment(),
            Err(ProjectionError::UnsupportedLeadingMarker(_))
        ));
        assert_eq!(item.raw_code_name(), Some(&b"COMMENT"[..]));
    }
    // A high byte in the value is separate from whole-name recognition.
    check(b"COMMENT:\xff;", true);
}
