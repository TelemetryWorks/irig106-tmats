//! Capture-only managed capacity, not admission, backing ownership or RSS.
use irig106_tmats::{
    Group, IndexToken, ManagedBudget, NameMatch, NamePartPattern, NamePattern, NameSegment,
    TmatsDocument,
};
use std::mem::size_of;
fn name<'d>(document: &'d TmatsDocument, pattern: NamePattern<'_>) -> NameMatch<'d> {
    document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap()
}
fn verify(name: &NameMatch<'_>) {
    let inventory = name.storage_inventory();
    assert_eq!(inventory.inline_capture_bytes(), size_of::<NameMatch<'_>>());
    assert_eq!(inventory.segment_count(), name.segments().len());
    assert!(inventory.segment_capacity() >= name.segments().len());
    let expected_segments = inventory.segment_capacity() * size_of::<NameSegment<'_>>();
    assert_eq!(inventory.segment_capacity_bytes(), Some(expected_segments));
    let mut expected_count = 0;
    let mut expected_capacity = 0;
    let mut expected_index_bytes = 0;
    let mut rows = name.index_storage();
    for (ordinal, segment) in name.segments().iter().enumerate() {
        let row = rows.next().unwrap();
        assert_eq!(row.segment_ordinal(), ordinal);
        assert_eq!(row.index_count(), segment.indices().len());
        assert!(row.index_capacity() >= row.index_count());
        expected_count += segment.indices().len();
        expected_capacity += row.index_capacity();
        let bytes = row.index_capacity() * size_of::<IndexToken<'_>>();
        assert_eq!(row.capacity_bytes(), Some(bytes));
        expected_index_bytes += bytes;
    }
    assert!(rows.next().is_none());
    assert_eq!(inventory.path_index_count(), Some(expected_count));
    assert_eq!(inventory.path_index_capacity(), Some(expected_capacity));
    assert_eq!(
        inventory.path_index_capacity_bytes(),
        Some(expected_index_bytes)
    );
    assert_eq!(
        inventory.managed_capture_bytes(),
        Some(size_of::<NameMatch<'_>>() + expected_segments + expected_index_bytes)
    );
}

#[test]
fn public_inventory_covers_nested_captures_without_mutating_identity_or_ledger() {
    // 106-24R1 Ch9 Table 9-7 D-x\MNF\N-y-n-m, p. 9-117.
    let source = b"D-01\\MNF\\N-002-3-0004:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let matched = name(&document, pattern);
    let mut ledger = ManagedBudget::default();
    ledger.try_add(7).unwrap();
    let before = (ledger.limit(), ledger.charged());
    for _ in 0..2 {
        verify(&matched);
        assert!(matched.storage_inventory().has_occurrence());
        assert_eq!(matched.storage_inventory().segment_count(), 2);
        assert_eq!(matched.storage_inventory().path_index_count(), Some(3));
        assert_eq!(matched.noncanonical_findings().count(), 3);
        assert_eq!(matched, name(&document, pattern));
    }
    assert_eq!((ledger.limit(), ledger.charged()), before);
    assert_eq!(document.source_bytes(), source);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

#[test]
fn absent_occurrence_uses_the_same_inline_type_without_extra_heap_charge() {
    // 106-24R1 Ch9 Table 9-2 G\PN, p. 9-10: no index tokens.
    let document = TmatsDocument::copy_source(b"G\\PN:x;").unwrap();
    let parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let pattern = NamePattern::new(Group::G, false, &parts).unwrap();
    let matched = name(&document, pattern);
    verify(&matched);
    let inventory = matched.storage_inventory();
    assert!(!inventory.has_occurrence());
    assert_eq!(inventory.path_index_count(), Some(0));
    assert_eq!(inventory.path_index_capacity_bytes(), Some(0));
    assert_eq!(
        inventory.managed_capture_bytes(),
        Some(
            size_of::<NameMatch<'_>>()
                + inventory.segment_capacity() * size_of::<NameSegment<'_>>()
        )
    );
}

#[test]
fn long_token_storage_remains_borrowed_not_a_digit_sized_allocation() {
    // 106-24R1 Ch9 Table 9-4 R-x\TK1-n, p. 9-48; INT-038 identity only.
    let source = b"R-1\\TK1-1234567890123456789012345678901234567890:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let matched = name(&document, pattern);
    verify(&matched);
    assert_eq!(matched.storage_inventory().path_index_count(), Some(1));
    let token = &matched.segments()[0].indices()[0];
    assert_eq!(token.raw_bytes().len(), 40);
    assert_eq!(
        token.raw_bytes().as_ptr(),
        document.source_bytes()[8..].as_ptr()
    );
    assert_eq!(document.source_bytes(), source);
}
