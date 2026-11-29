//! Group vocabulary: 106-24R1 Ch9 Table 9-1, p. 9-5; names §9.4.2, pp. 9-2/3.

use irig106_tmats::{Group, ProjectionError, Span, TmatsDocument};

/// Requirements: L3-READ-020
#[test]
fn all_baseline_group_identifiers_are_recognised() {
    // Literal table independent of the production mapping/case-folding.
    for (upper, lower, expected) in [
        (b'G', b'g', Group::G),
        (b'T', b't', Group::T),
        (b'R', b'r', Group::R),
        (b'M', b'm', Group::M),
        (b'P', b'p', Group::P),
        (b'D', b'd', Group::D),
        (b'B', b'b', Group::B),
        (b'S', b's', Group::S),
        (b'Q', b'q', Group::Q),
        (b'C', b'c', Group::C),
        (b'H', b'h', Group::H),
        (b'V', b'v', Group::V),
        (b'X', b'x', Group::X),
    ] {
        for byte in [upper, lower] {
            // Synthetic unknown attribute: only its group identifier is asserted.
            let source = [byte, b'\\', b'Z', b':', b'v', b';'];
            let document = TmatsDocument::copy_source(&source).unwrap();
            let item = document.raw_items().next().unwrap();
            assert_eq!(item.group(), Ok(Some(expected)));
            assert_eq!(item.raw_code_name(), Some(&source[..3]));
            assert_eq!(
                item.raw_code_name().unwrap().as_ptr(),
                document.source_bytes().as_ptr()
            );
            let mut output = Vec::new();
            document.write_to(&mut output).unwrap();
            assert_eq!(output, source);
        }
    }
}

/// Requirements: L3-READ-020
#[test]
fn no_other_ascii_head_is_aliased_to_a_group() {
    let allowed = b"GgTtRrMmPpDdBbSsQqCcHhVvXx";
    for byte in 0..128 {
        if allowed.contains(&byte) {
            continue;
        }
        let source = [byte, b'\\', b'Z', b':', b'v', b';'];
        let document = TmatsDocument::copy_source(&source).unwrap();
        assert_eq!(document.raw_items().next().unwrap().group(), Ok(None));
        assert_eq!(document.source_bytes(), source);
    }
}

/// Requirements: L3-READ-020
#[test]
fn unknown_groups_and_non_group_names_are_retained() {
    let source = b"Z-1\\ID:a;z-1\\ID:b;COMMENT:c;RR-1\\ID:d;GARBAGE:e;:f;R";
    let document = TmatsDocument::copy_source(source).unwrap();
    let items: Vec<_> = document.raw_items().collect();
    let expected: &[&[u8]] = &[
        b"Z-1\\ID:a;",
        b"z-1\\ID:b;",
        b"COMMENT:c;",
        b"RR-1\\ID:d;",
        b"GARBAGE:e;",
        b":f;",
        b"R",
    ];
    assert_eq!(items.len(), expected.len());
    for (item, raw) in items.iter().zip(expected) {
        assert_eq!(item.group(), Ok(None));
        assert_eq!(item.raw_bytes(), *raw);
    }
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
}

/// Requirements: L3-READ-020
/// Interpretations: INT-036
#[test]
fn group_recognition_uses_projection_but_never_validates_the_rest() {
    for source in [
        &b"R-1\\TK1-3:42;"[..],
        b"r\\UNKNOWN:v;",
        b"R-:v;",
        b"R:v;",
        b"R\\:v;",
        b" \tr\r\n-1\\UNKNOWN:v;",
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().next().unwrap();
        assert_eq!(item.group(), Ok(Some(Group::R)));
        assert_eq!(item.raw_bytes(), source);
    }
    for source in [
        &b"R 1\\ID:v;"[..],
        b"R1\\ID:v;",
        b"R/ID:v;",
        b"R -1\\ID:v;",
        b"G \\ID:v;",
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(document.raw_items().next().unwrap().group(), Ok(None));
    }
    let document = TmatsDocument::copy_source(b"R\0-1\\ID:v;").unwrap();
    assert_eq!(
        document.raw_items().next().unwrap().group(),
        Ok(Some(Group::R))
    );
    let findings: Vec<_> = document.character_findings().collect();
    assert_eq!(findings.len(), 2);
    assert!(
        findings
            .iter()
            .all(|finding| finding.span() == Span::new(1, 1, 10).unwrap())
    );
}

/// Requirements: L3-READ-020
/// Interpretations: INT-037
#[test]
fn group_recognition_cannot_bypass_encoding_guards() {
    for byte in 128..=255 {
        let source = [b'R', b'-', b'1', b'\\', byte, b':', b'v', b';'];
        let document = TmatsDocument::copy_source(&source).unwrap();
        let item = document.raw_items().next().unwrap();
        assert_eq!(
            item.group(),
            Err(ProjectionError::NonAsciiByte(Span::new(4, 1, 8).unwrap()))
        );
        assert_eq!(item.raw_code_name(), Some(&source[..5]));
    }
    let document = TmatsDocument::copy_source(b"\xef\xbb\xbfX:v;R-1\\ID:v;").unwrap();
    assert!(matches!(
        document.raw_items().nth(1).unwrap().group(),
        Err(ProjectionError::UnsupportedLeadingMarker(_))
    ));
    let document = TmatsDocument::copy_source(b"R-1\\ID:\xff;").unwrap();
    assert_eq!(
        document.raw_items().next().unwrap().group(),
        Ok(Some(Group::R))
    );
}
