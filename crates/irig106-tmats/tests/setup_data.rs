//! Library slicing prerequisites only; no core owners, run admission or Q22 proof.
use irig106_tmats::{Format1Data, Format1DataError};

#[test]
fn every_partition_preserves_prefix_text_and_borrows() {
    let source = b"\x07\x01\0\0X:a;\0\xff";
    for cuts in 0..512 {
        let mut spans = Vec::new();
        let mut starts = Vec::new();
        let mut start = 0;
        for end in 1..=source.len() {
            if end == source.len() || cuts & (1 << (end - 1)) != 0 {
                spans.push(&source[start..end]);
                starts.push(start);
                start = end;
            }
        }
        let data = Format1Data::new(&spans).unwrap();
        assert_eq!(data.csdw_bytes(), [7, 1, 0, 0]);
        assert_eq!(data.data_len(), 10);
        assert_eq!(data.text_len(), 6);
        for _ in 0..2 {
            let text: Vec<_> = data.text_spans().collect();
            let expected: Vec<_> = spans
                .iter()
                .zip(&starts)
                .filter_map(|(span, start)| {
                    let end = start + span.len();
                    (end > 4).then(|| &source[(*start).max(4)..end])
                })
                .collect();
            assert_eq!(text, expected);
            for (got, original) in text.iter().zip(&expected) {
                assert_eq!(got.as_ptr(), original.as_ptr());
            }
            assert_eq!(text.concat(), b"X:a;\0\xff");
        }
        assert_eq!(source, b"\x07\x01\0\0X:a;\0\xff");
    }
}

#[test]
fn short_data_and_empty_spans_never_fabricate_text() {
    assert_eq!(
        Format1Data::new(&[]).unwrap_err(),
        Format1DataError::ShortData { len: 0 }
    );
    let bytes = [11, 22, 33, 44];
    for len in 0..4 {
        let spans: [&[u8]; 3] = [&[], &bytes[..len], &[]];
        assert_eq!(
            Format1Data::new(&spans).unwrap_err(),
            Format1DataError::ShortData { len }
        );
    }
    let spans: [&[u8]; 7] = [&[], &bytes[..1], &[], &bytes[1..3], &[], &bytes[3..], &[]];
    let data = Format1Data::new(&spans).unwrap();
    assert_eq!(data.csdw_bytes(), bytes);
    assert_eq!(data.text_len(), 0);
    assert_eq!(data.text_spans().count(), 0);
}

#[test]
fn all_text_bytes_are_raw_and_empty_pieces_are_skipped() {
    let bytes: Vec<_> = (0..=255).collect();
    let prefix = [0xef, 0xbb, 0xbf, 0xff];
    let spans: [&[u8]; 5] = [&prefix, &[], &bytes[..128], &[], &bytes[128..]];
    let data = Format1Data::new(&spans).unwrap();
    assert_eq!(data.csdw_bytes(), prefix);
    assert_eq!(data.text_len(), 256);
    let text: Vec<_> = data.text_spans().collect();
    assert_eq!(text.len(), 2);
    assert_eq!(text[0].as_ptr(), bytes.as_ptr());
    assert_eq!(text[1].as_ptr(), bytes[128..].as_ptr());
    assert_eq!(text.concat(), bytes);
}

#[test]
fn synthetic_256_spans_have_no_production_span_cap_or_per_span_prefix_skip() {
    // One shared backing allocation: not 256 distinct core block owners.
    let block = vec![0xa5; 512 * 1024];
    let spans = vec![block.as_slice(); 256];
    let data = Format1Data::new(&spans).unwrap();
    assert_eq!(data.data_len(), 134_217_728);
    assert_eq!(data.text_len(), 134_217_724);
    assert_eq!(data.csdw_bytes(), [0xa5; 4]);
    let text: Vec<_> = data.text_spans().collect();
    assert_eq!(text.len(), 256);
    assert_eq!(text[0].len(), 524_284);
    assert_eq!(text[0].as_ptr(), block[4..].as_ptr());
    for span in &text[1..] {
        assert_eq!(span.len(), 524_288);
        assert_eq!(span.as_ptr(), block.as_ptr());
    }
    assert_eq!(text.iter().map(|s| s.len()).sum::<usize>(), 134_217_724);
}
