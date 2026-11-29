//! Source-storage fixtures only, not parsed or conforming TMATS documents.

use irig106_tmats::{Span, TmatsDocument};

/// Requirements: L3-READ-001
#[test]
fn document_owns_original_bytes() {
    let expected = [b'X', b':', 0, 255, 195, b'(', b'\r', b'\n', b';'];
    let document = {
        let mut input = expected.to_vec();
        let document = TmatsDocument::copy_source(&input).expect("copy fixture");
        assert_ne!(document.source_bytes().as_ptr(), input.as_ptr());
        input.fill(b'?');
        assert_eq!(document.source_bytes(), expected);
        document
    };
    assert_eq!(document.source_bytes(), expected);
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TmatsDocument>();
}

/// Requirements: L3-READ-002
#[test]
fn raw_access_preserves_non_utf8() {
    let expected = [b'X', b':', 0, 255, 195, b'(', b'\r', b'\n', b';'];
    let document = {
        let mut input = expected.to_vec();
        let document = TmatsDocument::copy_source(&input).expect("copy fixture");
        input.fill(b'?');
        document
    };
    let span = Span::new(2, 4, expected.len()).expect("fixture range");
    let raw = document.raw_bytes(span).expect("range fits source");
    assert_eq!(raw, &[0, 255, 195, b'(']);
    assert_eq!(raw.as_ptr(), document.source_bytes()[2..].as_ptr());
    assert!(std::str::from_utf8(raw).is_err());
    let item = document.raw_items().next().expect("raw candidate");
    assert_eq!(item.raw_code_name(), Some(&b"X"[..]));
    assert_eq!(item.raw_value(), Some(&expected[2..8]));
    assert_eq!(
        item.raw_value().unwrap().as_ptr(),
        document.source_bytes()[2..].as_ptr()
    );
    assert_eq!(
        item.value_as_str_lossy().unwrap(),
        "\0\u{fffd}\u{fffd}(\r\n"
    );
    assert_eq!(item.value_as_latin1().unwrap(), "\0\u{ff}\u{c3}(\r\n");
    assert_eq!(item.code_name_as_str_lossy().unwrap(), "X");
    assert_eq!(item.code_name_as_latin1().unwrap(), "X");
    assert_eq!(item.raw_value(), Some(&expected[2..8]));
    assert_eq!(document.raw_bytes(span), Some(&[0, 255, 195, b'('][..]));
    assert_eq!(document.source_bytes(), expected);
}

/// Requirements: L3-READ-001
#[test]
fn source_storage_retains_empty_and_every_byte_value() {
    let empty = TmatsDocument::copy_source(b"").expect("empty source");
    assert!(empty.source_bytes().is_empty());
    for byte in 0..=u8::MAX {
        for expected in [
            &[byte][..],
            &[byte, !byte][..],
            &[byte, byte, b'\r', b'\n'][..],
        ] {
            let document = {
                let input = expected.to_vec();
                TmatsDocument::copy_source(&input).expect("copy arbitrary bytes")
            };
            assert_eq!(document.source_bytes(), expected);
        }
    }
}

/// Requirements: L3-ROB-002
#[test]
fn document_range_access_uses_its_actual_source() {
    let document = TmatsDocument::copy_source(b"abc").expect("copy fixture");
    assert_eq!(
        document.raw_bytes(Span::new(1, 2, 32).unwrap()),
        Some(&b"bc"[..])
    );
    assert_eq!(
        document.raw_bytes(Span::new(3, 0, 32).unwrap()),
        Some(&b""[..])
    );
    assert_eq!(document.raw_bytes(Span::new(3, 1, 32).unwrap()), None);
    assert_eq!(document.raw_bytes(Span::new(4, 0, 32).unwrap()), None);
    let huge = Span::new(usize::MAX, 0, usize::MAX).expect("integer-only range");
    assert_eq!(document.raw_bytes(huge), None);
    assert_eq!(document.source_bytes(), b"abc");
}
