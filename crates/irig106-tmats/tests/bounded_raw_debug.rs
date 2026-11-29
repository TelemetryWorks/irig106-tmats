//! Rust Debug is bounded metadata, not a raw display/report/wire contract.
use irig106_tmats::{CharacterFieldKind, CharacterFindingKind, Span, TmatsDocument};
use std::fmt::{self, Debug, Write};

struct CappedSink {
    used: usize,
}
impl Write for CappedSink {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let next = self.used.checked_add(text.len()).ok_or(fmt::Error)?;
        if next > 512 {
            return Err(fmt::Error);
        }
        self.used = next;
        Ok(())
    }
}
fn bounded(value: &impl Debug) {
    let mut sink = CappedSink { used: 0 };
    assert!(write!(&mut sink, "{value:?}").is_ok());
    let mut sink = CappedSink { used: 0 };
    assert!(write!(&mut sink, "{value:#?}").is_ok());
}

#[test]
fn raw_document_views_debug_only_counts_and_source_coordinates() {
    let source = b"X:a;\xff;\0Y:\0;";
    let document = TmatsDocument::copy_source(source).unwrap();
    assert_eq!(
        format!("{document:?}"),
        "TmatsDocument { source_len: 11, region_count: 3, .. }"
    );
    let mut items = document.raw_items();
    assert_eq!(
        format!("{items:?}"),
        "RawItems { source_len: 11, remaining_regions: 3, .. }"
    );
    let first = items.next().unwrap();
    assert_eq!(
        format!("{items:?}"),
        "RawItems { source_len: 11, remaining_regions: 2, .. }"
    );
    assert_eq!(
        format!("{first:?}"),
        "RawItem { raw_span: Span { start: 0, len: 4 }, code_name_span: Some(Span { start: 0, len: 1 }), value_span: Some(Span { start: 2, len: 1 }), .. }"
    );
    let projection = document
        .code_name_projection(Span::new(0, 1, 11).unwrap())
        .unwrap();
    assert_eq!(
        format!("{projection:?}"),
        "ByteProjection { raw_span: Span { start: 0, len: 1 }, window_start: 0, window_len: 1, .. }"
    );
    assert_eq!(projection.located_bytes().collect::<Vec<_>>(), [(0, b'X')]);
    assert_eq!(first.raw_code_name(), Some(b"X".as_slice()));
    assert_eq!(first.raw_value(), Some(b"a".as_slice()));
    assert_eq!(first.raw_bytes(), b"X:a;");
    assert_eq!(first.raw_bytes().as_ptr(), document.source_bytes().as_ptr());
    let raw_only = items.next().unwrap();
    assert_eq!(
        format!("{raw_only:?}"),
        "RawItem { raw_span: Span { start: 4, len: 2 }, code_name_span: None, value_span: None, .. }"
    );
    let tail = items.next().unwrap();
    let projected = document
        .code_name_projection(tail.region().code_name_span().unwrap())
        .unwrap();
    assert_eq!(
        format!("{projected:?}"),
        "ByteProjection { raw_span: Span { start: 6, len: 2 }, window_start: 7, window_len: 1, .. }"
    );
    assert_eq!(projected.raw_bytes(), b"\0Y");
    assert_eq!(projected.located_bytes().collect::<Vec<_>>(), [(7, b'Y')]);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

#[test]
fn scanner_debug_does_not_consume_or_format_payload_or_pending_findings() {
    let document = TmatsDocument::copy_source(b"X:a;\xff;\0Y:\0;").unwrap();
    let mut regions = document.framed_regions();
    assert_eq!(
        format!("{regions:?}"),
        "FramedRegions { source_len: 11, cursor: 0, .. }"
    );
    assert_eq!(
        regions.next().unwrap().raw_span(),
        Span::new(0, 4, 11).unwrap()
    );
    assert_eq!(
        format!("{regions:?}"),
        "FramedRegions { source_len: 11, cursor: 4, .. }"
    );
    let mut framing = document.framing_findings();
    assert_eq!(
        format!("{framing:?}"),
        "FramingFindings { source_len: 11, .. }"
    );
    assert_eq!(framing.next().unwrap().span(), Span::new(4, 2, 11).unwrap());
    let mut high = document.non_ascii_findings();
    assert_eq!(
        format!("{high:?}"),
        "NonAsciiFindings { source_len: 11, cursor: 0, .. }"
    );
    assert_eq!(high.next().unwrap().span(), Span::new(4, 1, 11).unwrap());
    assert_eq!(
        format!("{high:?}"),
        "NonAsciiFindings { source_len: 11, cursor: 5, .. }"
    );
    let mut characters = document.character_findings();
    assert_eq!(
        format!("{characters:?}"),
        "CharacterFindings { source_len: 11, pending_count: 0, .. }"
    );
    let notice = characters.next().unwrap();
    assert_eq!(
        format!("{notice:?}"),
        "CharacterFinding { kind: NulFieldInformation, field_kind: CodeName, field_span: Span { start: 6, len: 2 }, span: Span { start: 6, len: 1 }, .. }"
    );
    assert_eq!(notice.kind(), CharacterFindingKind::NulFieldInformation);
    assert_eq!(notice.field_kind(), CharacterFieldKind::CodeName);
    assert_eq!(
        notice.locations().collect::<Vec<_>>(),
        [Span::new(6, 1, 11).unwrap()]
    );
    assert_eq!(
        format!("{characters:?}"),
        "CharacterFindings { source_len: 11, pending_count: 1, .. }"
    );
    assert_eq!(
        characters.next().unwrap().locations().collect::<Vec<_>>(),
        [Span::new(9, 1, 11).unwrap()]
    );
    assert!(characters.next().is_none());
}

#[test]
fn large_source_and_region_collections_fit_a_fixed_debug_sink() {
    let mut source = b"X:".to_vec();
    source.extend(std::iter::repeat_n(b'A', 1 << 20));
    source.extend_from_slice(b"\0;");
    source.extend(std::iter::repeat_n(b';', 4096));
    let document = TmatsDocument::copy_source(&source).unwrap();
    let first = document.raw_items().next().unwrap();
    let projection = document
        .text_value_projection(first.region().value_span().unwrap())
        .unwrap();
    let mut characters = document.character_findings();
    let notice = characters.next().unwrap();
    bounded(&document);
    bounded(&first);
    bounded(&projection);
    bounded(&document.raw_items());
    bounded(&document.framed_regions());
    bounded(&document.framing_findings());
    bounded(&document.non_ascii_findings());
    bounded(&characters);
    bounded(&notice);
    assert_eq!(document.storage_inventory().region_count(), 4097);
    assert_eq!(notice.field_kind(), CharacterFieldKind::Value);
    assert_eq!(
        notice.locations().collect::<Vec<_>>(),
        [Span::new((1 << 20) + 2, 1, source.len()).unwrap()]
    );
    assert_eq!(document.source_bytes(), source);
    assert_eq!(projection.raw_bytes(), &source[2..(1 << 20) + 3]);
}
