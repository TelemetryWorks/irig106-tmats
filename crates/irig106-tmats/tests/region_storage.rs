//! Compact physical storage/inventory prerequisites; no aggregate budget claim.

use irig106_tmats::{FramedRegion, Span, TmatsDocument};
use std::mem::size_of;

// Same fields as FramedRegion at #124 fa4188e. This is a layout baseline,
// not a parser oracle; all framing behavior has independent literal fixtures.
struct PreviousRegionLayout {
    _raw: Span,
    _name: Option<Span>,
    _value: Option<Span>,
    _colon: Option<Span>,
    _semicolon: Option<Span>,
}

#[test]
fn measure_region_storage_layout() {
    let source = [b';'; 4096];
    let document = TmatsDocument::copy_source(&source).unwrap();
    let usage = document.storage_inventory();
    assert_eq!(size_of::<FramedRegion>(), 3 * size_of::<usize>());
    assert!(size_of::<FramedRegion>() < size_of::<PreviousRegionLayout>());
    assert_eq!(usage.region_count(), 4096);
    assert!(usage.region_capacity() >= usage.region_count());
    assert_eq!(
        usage.region_capacity_bytes(),
        usage
            .region_capacity()
            .checked_mul(size_of::<FramedRegion>())
    );
    assert_eq!(
        usage.vector_capacity_bytes(),
        usage
            .source_capacity()
            .checked_add(usage.region_capacity_bytes().unwrap())
    );
    println!(
        "pointer_bytes={} before_field_layout_bytes={} after_region_bytes={} source_len={} source_capacity={} region_count={} region_capacity={} metadata_capacity_bytes={} vector_capacity_bytes={} inline_document_bytes={}",
        size_of::<usize>(),
        size_of::<PreviousRegionLayout>(),
        size_of::<FramedRegion>(),
        usage.source_len(),
        usage.source_capacity(),
        usage.region_count(),
        usage.region_capacity(),
        usage.region_capacity_bytes().unwrap(),
        usage.vector_capacity_bytes().unwrap(),
        usage.inline_document_bytes()
    );
    assert_eq!(document.raw_items().count(), 4096);
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn storage_inventory_counts_empty_and_raw_only_regions_without_changing_bytes() {
    for (source, regions) in [
        (&b""[..], 0),
        (b";", 1),
        (b";;;;", 4),
        (b"X:v;tail", 2),
        (b"\0\xff", 1),
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let usage = document.storage_inventory();
        assert_eq!(usage.source_len(), source.len());
        assert!(usage.source_capacity() >= source.len());
        assert_eq!(usage.region_count(), regions);
        assert!(usage.region_capacity() >= regions);
        assert_eq!(usage.inline_document_bytes(), size_of::<TmatsDocument>());
        assert_eq!(usage, document.storage_inventory());
        let mut replay = Vec::new();
        document.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
}
