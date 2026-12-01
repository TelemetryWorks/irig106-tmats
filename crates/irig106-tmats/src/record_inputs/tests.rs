use super::*;
use crate::{
    ManagedBudget,
    setup_layout::{LayoutPremise, LayoutRequest},
    source_observation::{CoreSetupObservation, SourceLabels},
};
use ExactSetupLayout as E;
use irig106_core::{
    BLOCK_BYTES, BlockPool, EditionPolicy, PacketBuf, WholePacketReader, WholePolicy,
};
use std::{
    io::Cursor,
    time::{Duration, Instant},
};
const EDITIONS: [E; 14] = [
    E::V04,
    E::V05,
    E::V07,
    E::V09,
    E::V11,
    E::V13,
    E::V15,
    E::V17,
    E::V19,
    E::V20,
    E::V22,
    E::V23,
    E::V24,
    E::V24R1,
];
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
// Real core fixture: 106-24R1 primary header and trailer geometry; as in R1a.
fn frame(
    kind: u8,
    revision: u8,
    channel: u16,
    data: &[u8],
    secondary: Option<[u8; 12]>,
    checksum: Option<bool>,
) -> Vec<u8> {
    let h = if secondary.is_some() { 36 } else { 24 };
    let width = usize::from(checksum.is_some());
    let len = (h + data.len() + width + 3) & !3;
    let mut b = vec![0; len];
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&channel.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(data.len() as u32).to_le_bytes());
    b[12] = revision;
    b[13] = 255;
    b[14] = if secondary.is_some() { 0x80 } else { 0 } | width as u8;
    b[15] = kind;
    if let Some(s) = secondary {
        b[24..36].copy_from_slice(&s)
    }
    b[h..h + data.len()].copy_from_slice(data);
    if let Some(valid) = checksum {
        b[len - 1] = b[h..len - 1]
            .iter()
            .fold(0u8, |sum, x| sum.wrapping_add(*x))
            ^ u8::from(!valid);
    }
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
fn reader(
    bytes: Vec<u8>,
    verify: bool,
) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let b = PacketBuf::new(pool.clone()).unwrap();
    let r = WholePacketReader::stream(
        Cursor::new(bytes),
        WholePolicy::new()
            .with_edition(EditionPolicy::Unknown(42))
            .with_stream_opt_in(true)
            .with_data_checksum_verification(verify),
        pool.clone(),
    )
    .unwrap();
    (r, b, pool)
}
fn raw(p: CorePacketSource<'_>) -> CoreSetupObservation<'_> {
    CoreSetupObservation::project(
        p,
        SourceLabels {
            recording: Some(1),
            input: Some(2),
            packet_ordinal: Some(3),
        },
    )
    .unwrap()
}
fn data(word: u32, len: usize) -> Vec<u8> {
    let mut b = vec![0; len];
    let n = len.min(4);
    b[..n].copy_from_slice(&word.to_le_bytes()[..n]);
    b
}
fn context(e: E) -> [LayoutPremise<'static>; 1] {
    [LayoutPremise::caller(
        LayoutRequest::Supported(e),
        Some(2),
        "literal context",
    )]
}

#[test]
fn join_operands_preserve_every_raw_code_flag_and_historical_absence() {
    for code in 0..=255u8 {
        for flag in [false, true] {
            let word = u32::from(code) | 0x100 | if flag { 0x200 } else { 0 };
            let (mut r, mut b, _) = reader(frame(1, 255, 7, &data(word, 8), None, None), false);
            r.next_packet_into(&mut b, deadline()).unwrap();
            let source = CorePacketSource::new(&b).unwrap();
            let original = raw(source);
            let before = original.observation();
            for e in EDITIONS {
                let premises = context(e);
                let c = SetupLayoutContext::explicit(&premises);
                let fields = BoundSetupFields::bind(&original, source, Some(&c)).unwrap();
                let joined = BoundJoinOperands::project(&fields, source, &c).unwrap();
                let o = joined.observation();
                assert_eq!(
                    o.fields.format,
                    if matches!(e, E::V04 | E::V05 | E::V07) {
                        None
                    } else {
                        Some(flag)
                    }
                );
                assert_eq!(
                    o.fields.rccver,
                    if matches!(e, E::V04 | E::V05) {
                        None
                    } else {
                        Some(code)
                    }
                );
                let mut expected = before;
                expected.fields.format = o.fields.format;
                expected.fields.rccver = o.fields.rccver;
                assert_eq!(o, expected);
                assert_eq!(original.observation(), before);
                assert_eq!((before.fields.format, before.fields.rccver), (None, None));
                assert!(std::ptr::eq(joined.binding(), &fields));
                joined.validate_receiver(source, &c).unwrap();
                assert_eq!(joined.binding_agreement(&joined), Some(true));
            }
        }
    }
}

#[test]
fn join_source_context_and_derived_fields_are_revalidated_without_aliasing_premises() {
    let bytes = frame(1, 9, 7, &data(0x30e, 8), None, None);
    let (mut r, mut b, _) = reader(bytes.clone(), false);
    r.next_packet_into(&mut b, deadline()).unwrap();
    let source = CorePacketSource::new(&b).unwrap();
    let original = raw(source);
    let premises = context(E::V24R1);
    let c = SetupLayoutContext::explicit(&premises);
    let equal = SetupLayoutContext::explicit(&premises);
    let f = BoundSetupFields::bind(&original, source, Some(&c)).unwrap();
    let mut a = BoundJoinOperands::project(&f, source, &c).unwrap();
    let f2 = BoundSetupFields::bind(&original, source, Some(&equal)).unwrap();
    let a2 = BoundJoinOperands::project(&f2, source, &equal).unwrap();
    assert_eq!(a.binding_agreement(&a2), None);
    let different = context(E::V20);
    let dc = SetupLayoutContext::explicit(&different);
    let df = BoundSetupFields::bind(&original, source, Some(&dc)).unwrap();
    let da = BoundJoinOperands::project(&df, source, &dc).unwrap();
    assert_eq!(a.binding_agreement(&da), Some(false));
    assert!(a.validate_receiver(source, &equal).is_err());
    let (mut rr, mut bb, _) = reader(bytes, false);
    rr.next_packet_into(&mut bb, deadline()).unwrap();
    assert!(
        a.validate_receiver(CorePacketSource::new(&bb).unwrap(), &c)
            .is_err()
    );
    a.observation.fields.rccver = Some(13);
    assert_eq!(
        a.validate_receiver(source, &c),
        Err(InputError::InconsistentProjection)
    );
}

// Literal source rows: code table, format1 figures/pages, format2 figures/pages.
const SOURCES: [(E, &str, &str, Option<&str>, u8); 12] = [
    (
        E::V07,
        "Table10-7 p.10-35",
        "10.6.3.2 Fig.10-22/23/24 pp.10-47-48",
        None,
        3,
    ),
    (
        E::V09,
        "Table10-7 p.10-32",
        "10.6.3.2 Fig.10-22/23/24 pp.10-44-45",
        None,
        3,
    ),
    (
        E::V11,
        "Table10-7 p.10-33",
        "10.6.3.2 Fig.10-26/27/28 pp.10-44-45",
        None,
        3,
    ),
    (
        E::V13,
        "Table10-10 p.10-30",
        "10.6.3.2 Fig.10-19/20/21 pp.10-44-45",
        None,
        3,
    ),
    (
        E::V15,
        "Table10-10 p.10-27",
        "10.6.3.2 Fig.10-19/20/21 pp.10-41-42",
        None,
        6,
    ),
    (
        E::V17,
        "Table11-4 p.11-6",
        "11.2.3.2 Fig.11-11/12/13 pp.11-20-23",
        Some("11.2.3.3 Fig.11-14/15/16 pp.11-23-24"),
        6,
    ),
    (
        E::V19,
        "Table11-4 p.11-6",
        "11.2.3.2 Fig.11-12/13/14 pp.11-22-24",
        Some("11.2.3.3 Fig.11-15/16/17 pp.11-25-26"),
        6,
    ),
    (
        E::V20,
        "Table11-4 p.11-6",
        "11.2.3.2 Fig.11-12/13/14 pp.11-22-24",
        Some("11.2.3.3 Fig.11-15/16/17 pp.11-25-26"),
        6,
    ),
    (
        E::V22,
        "Table11-4 pp.11-6-7",
        "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        6,
    ),
    (
        E::V23,
        "Table11-4 pp.11-6-7",
        "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        6,
    ),
    (
        E::V24,
        "Table11-4 pp.11-6-7",
        "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        6,
    ),
    (
        E::V24R1,
        "Table11-4 pp.11-6-7",
        "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        6,
    ),
];
#[test]
fn marker_exact_profile_type_revision_and_channel_findings_are_independent() {
    for kind in [1, 0x10, 0x11, 0x12, 0x13, 0x17, 0x40] {
        for revision in [3, 6, 8, 255] {
            for channel in [0, 7] {
                let (mut r, mut b, _) = reader(
                    frame(kind, revision, channel, &data(0, 12), None, None),
                    false,
                );
                r.next_packet_into(&mut b, deadline()).unwrap();
                let source = CorePacketSource::new(&b).unwrap();
                for e in EDITIONS {
                    let premises = context(e);
                    let c = SetupLayoutContext::explicit(&premises);
                    let m = BoundMarkerGuards::read(source, &c).unwrap();
                    let x = m.readings();
                    assert!(std::ptr::eq(m.context(), &c));
                    assert!(std::ptr::eq(m.descriptor(), e.descriptor()));
                    let row = SOURCES.iter().find(|x| x.0 == e);
                    let expected = if ![0x11, 0x12].contains(&kind) {
                        Eligibility::NotMarker
                    } else if row.is_none() {
                        Eligibility::UnsupportedProfile
                    } else if kind == 0x12 && row.unwrap().3.is_none() {
                        Eligibility::ReservedType
                    } else if kind == 0x11 {
                        Eligibility::Recognized(MarkerKind::Format1)
                    } else {
                        Eligibility::Recognized(MarkerKind::Format2)
                    };
                    assert_eq!(x.eligibility, expected);
                    if let Some((_, table, f1, f2, f1_rev)) = row {
                        let p = m.profile().unwrap();
                        assert_eq!(p.edition, e);
                        assert_eq!((p.type_table, p.format1, p.format2), (*table, *f1, *f2));
                        assert_eq!(p.format1_revision, *f1_rev);
                        if let Eligibility::Recognized(k) = expected {
                            let expected = if k == MarkerKind::Format1 { *f1_rev } else { 8 };
                            assert_eq!(
                                x.revision,
                                if revision == expected {
                                    Revision::Supported { expected }
                                } else {
                                    Revision::Unsupported {
                                        expected,
                                        actual: revision,
                                    }
                                }
                            );
                        }
                    } else {
                        assert!(m.profile().is_none())
                    }
                    let modern = matches!(
                        e,
                        E::V17 | E::V19 | E::V20 | E::V22 | E::V23 | E::V24 | E::V24R1
                    );
                    let finding = matches!(
                        x.channel_use,
                        ChannelUse::Finding {
                            packet_offset: 0,
                            source: "11.2.1.1 b p.11-5"
                        }
                    );
                    assert_eq!(
                        finding,
                        modern && [0x11, 0x12].contains(&kind) && channel == 0
                    );
                    assert!(std::ptr::eq(m.source().info(), source.info()));
                    m.validate_receiver(source, &c).unwrap();
                }
            }
        }
    }
}

#[test]
fn literal_geometry_raw_clock_fields_and_unsupported_shapes_never_become_trust() {
    for (kind, word, expected) in [
        (0x11, 0x000000ff, 10),
        (0x11, 0x000003ff, 12),
        (0x12, 0, 12),
        (0x12, 0x11, 12),
        (0x12, 0x20, 12),
    ] {
        for len in [0, 1, 3, 4, 9, 10, 11, 12, 13] {
            let (mut r, mut b, _) = reader(
                frame(
                    kind,
                    if kind == 0x11 { 6 } else { 8 },
                    7,
                    &data(word, len),
                    None,
                    None,
                ),
                false,
            );
            r.next_packet_into(&mut b, deadline()).unwrap();
            let source = CorePacketSource::new(&b).unwrap();
            let premises = context(E::V24R1);
            let c = SetupLayoutContext::explicit(&premises);
            let m = BoundMarkerGuards::read(source, &c).unwrap();
            let x = m.readings();
            assert_eq!(
                x.prefix,
                if len >= 4 {
                    Some(word.to_le_bytes())
                } else {
                    None
                }
            );
            let expected_geometry = if len < 4 {
                Geometry::ShortCsdw { actual: len }
            } else if len == expected {
                Geometry::Supported {
                    csdw: Span::new(24, 4, source.packet_facts().packet_length() as usize).unwrap(),
                    body: Span::new(
                        28,
                        expected - 4,
                        source.packet_facts().packet_length() as usize,
                    )
                    .unwrap(),
                }
            } else {
                Geometry::UnsupportedShape {
                    actual: len,
                    expected,
                }
            };
            assert_eq!(x.geometry, expected_geometry);
            assert_eq!(
                (x.secondary, x.data_checksum),
                (CheckReading::NotApplicable, CheckReading::NotApplicable)
            );
            if len >= 4 {
                match x.clock.unwrap() {
                    ClockReadings::Format1 { date, fmt, src, .. } => {
                        assert_eq!((date, fmt, src), (((word >> 8) & 15) as u8, 15, 15));
                    }
                    ClockReadings::Format2 { ntf, ts, .. } => {
                        assert_eq!((ntf, ts), (((word >> 4) & 15) as u8, (word & 15) as u8))
                    }
                }
            }
        }
    }
    for selector in 3..=15 {
        let (mut r, mut b, _) = reader(
            frame(0x12, 8, 7, &data(selector << 4, 12), None, None),
            false,
        );
        r.next_packet_into(&mut b, deadline()).unwrap();
        let premises = context(E::V17);
        let c = SetupLayoutContext::explicit(&premises);
        assert_eq!(
            BoundMarkerGuards::read(CorePacketSource::new(&b).unwrap(), &c)
                .unwrap()
                .readings()
                .geometry,
            Geometry::UnsupportedSelector {
                raw: selector as u8
            }
        );
    }
}

#[test]
fn core_selected_checksum_qualifications_preserve_every_original_reading_and_never_use_word_or() {
    // byte_sum106, word_sum0x2644, reserved0x1234; zero array makes both readings valid.
    for (secondary, byte, word) in [
        (None, None, None),
        (Some([0; 12]), Some(true), Some(true)),
        (
            Some([1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12, 106, 0]),
            Some(true),
            Some(false),
        ),
        (
            Some([1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12, 0x44, 0x26]),
            Some(false),
            Some(true),
        ),
        (
            Some([1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12, 107, 0]),
            Some(false),
            Some(false),
        ),
    ] {
        for checksum in [None, Some(true), Some(false)] {
            for verify in [false, true] {
                let (mut r, mut b, pool) =
                    reader(frame(0x11, 6, 7, &data(0, 10), secondary, checksum), verify);
                r.next_packet_into(&mut b, deadline()).unwrap();
                let source = CorePacketSource::new(&b).unwrap();
                let premises = context(E::V24R1);
                let c = SetupLayoutContext::explicit(&premises);
                let before = format!("{:?}", pool.stats().unwrap());
                let ledger = ManagedBudget::default();
                let charged = ledger.charged();
                let m = BoundMarkerGuards::read(source, &c).unwrap();
                let x = m.readings();
                assert!(std::ptr::eq(m.source().info(), b.info().unwrap()));
                let h = if secondary.is_some() { 36 } else { 24 };
                let bound = source.packet_facts().packet_length() as usize;
                assert_eq!(
                    x.geometry,
                    Geometry::Supported {
                        csdw: Span::new(h, 4, bound).unwrap(),
                        body: Span::new(h + 4, 6, bound).unwrap(),
                    }
                );
                assert_eq!(
                    m.source()
                        .info()
                        .secondary_integrity
                        .as_ref()
                        .map(|s| s.byte_valid()),
                    byte
                );
                assert_eq!(
                    m.source()
                        .info()
                        .secondary_integrity
                        .as_ref()
                        .map(|s| s.word_valid()),
                    word
                );
                assert_eq!(
                    x.secondary,
                    match byte {
                        None => CheckReading::NotApplicable,
                        Some(true) => CheckReading::Passed,
                        Some(false) => CheckReading::Failed,
                    }
                );
                assert_eq!(
                    x.data_checksum,
                    match (checksum, verify) {
                        (None, _) => CheckReading::NotApplicable,
                        (Some(_), false) => CheckReading::Unavailable,
                        (Some(true), true) => CheckReading::Passed,
                        (Some(false), true) => CheckReading::Failed,
                    }
                );
                assert_eq!(ledger.charged(), charged);
                assert_eq!(format!("{:?}", pool.stats().unwrap()), before);
            }
        }
    }
}

#[test]
fn marker_receiver_context_corruption_and_bounded_debug_never_forge_a_reading() {
    let bytes = frame(0x11, 6, 0, &data(0, 10), None, None);
    let (mut r, mut b, _) = reader([bytes.clone(), bytes.clone()].concat(), false);
    r.next_packet_into(&mut b, deadline()).unwrap();
    r.next_packet_into(&mut b, deadline()).unwrap();
    let source = CorePacketSource::new(&b).unwrap();
    let premises = context(E::V24R1);
    let c = SetupLayoutContext::explicit(&premises);
    let same = SetupLayoutContext::explicit(&premises);
    let mut m = BoundMarkerGuards::read(source, &c).unwrap();
    assert!(matches!(
        m.readings().channel_use,
        ChannelUse::Finding {
            packet_offset: 36,
            ..
        }
    ));
    assert_eq!(
        m.validate_receiver(source, &same),
        Err(InputError::ContextMismatch)
    );
    let (mut r2, mut b2, _) = reader([bytes.clone(), bytes].concat(), false);
    r2.next_packet_into(&mut b2, deadline()).unwrap();
    r2.next_packet_into(&mut b2, deadline()).unwrap();
    assert_eq!(
        m.validate_receiver(CorePacketSource::new(&b2).unwrap(), &c),
        Err(InputError::InconsistentSource)
    );
    let original = m.readings;
    for n in 0..8 {
        m.readings = original;
        match n {
            0 => m.readings.prefix = Some([255; 4]),
            1 => m.readings.eligibility = Eligibility::NotMarker,
            2 => m.readings.revision = Revision::NotApplicable,
            3 => m.readings.geometry = Geometry::NotApplicable,
            4 => m.readings.secondary = CheckReading::Passed,
            5 => m.readings.data_checksum = CheckReading::Failed,
            6 => m.readings.channel_use = ChannelUse::NotTime,
            _ => m.readings.clock = None,
        };
        assert_eq!(
            m.validate_receiver(source, &c),
            Err(InputError::InconsistentProjection)
        );
    }
    m.readings = original;
    let correct_profile = m.profile;
    m.profile = Some(&PROFILES[0]);
    assert_eq!(
        m.validate_receiver(source, &c),
        Err(InputError::InconsistentProjection)
    );
    m.profile = correct_profile;
    let correct_descriptor = m.descriptor;
    m.descriptor = E::V07.descriptor();
    assert_eq!(
        m.validate_receiver(source, &c),
        Err(InputError::InconsistentProjection)
    );
    m.descriptor = correct_descriptor;
    let debug = format!("{m:?}");
    assert!(debug.len() < 1000);
    assert!(debug.contains("V24R1"));
    assert!(!debug.contains("byte_sum"));
    let empty = SetupLayoutContext::explicit(&[]);
    assert!(matches!(
        BoundMarkerGuards::read(source, &empty),
        Err(InputError::Layout(LayoutReadError::MissingContext))
    ));
}

#[test]
fn prefix_extraction_covers_all_partitions_empty_seams_and_real_two_span_unsupported_data() {
    let raw = b"\xff\x03\x00\x80abcdef";
    for cuts in 0..(1 << (raw.len() - 1)) {
        for empties in [false, true] {
            let mut parts = Vec::new();
            let mut start = 0;
            for cut in 1..raw.len() {
                if cuts & (1 << (cut - 1)) != 0 {
                    parts.push(&raw[start..cut]);
                    if empties {
                        parts.push(&b""[..]);
                    }
                    start = cut;
                }
            }
            parts.push(&raw[start..]);
            assert_eq!(
                read_prefix(parts.into_iter(), raw.len()).unwrap(),
                Some([255, 3, 0, 128])
            );
        }
    }
    assert_eq!(read_prefix([&b"ab"[..]].into_iter(), 2).unwrap(), None);
    assert_eq!(
        read_prefix([&b"abc"[..]].into_iter(), 4),
        Err(InputError::InconsistentSource)
    );
    let (mut r, mut b, _) = reader(
        frame(0x11, 6, 7, &data(0, BLOCK_BYTES + 10), None, None),
        false,
    );
    r.next_packet_into(&mut b, deadline()).unwrap();
    let source = CorePacketSource::new(&b).unwrap();
    assert_eq!(source.data_spans().count(), 2);
    let premises = context(E::V24R1);
    let c = SetupLayoutContext::explicit(&premises);
    let m = BoundMarkerGuards::read(source, &c).unwrap();
    assert_eq!(
        m.readings().geometry,
        Geometry::UnsupportedShape {
            actual: BLOCK_BYTES + 10,
            expected: 10
        }
    );
    assert_eq!(m.readings().prefix, Some([0; 4]));
}

#[test]
fn raw_clock_absence_reserved_bits_and_clock_none_are_not_conflated_with_checksums() {
    // DATE=E (month/year plus reserved bits), FMT=F, SRC=F, ITS=F only from17.
    let (mut r, mut b, _) = reader(frame(0x11, 6, 7, &data(0xa000_feff, 12), None, None), false);
    r.next_packet_into(&mut b, deadline()).unwrap();
    let source = CorePacketSource::new(&b).unwrap();
    for e in EDITIONS.into_iter().skip(2) {
        let premises = context(e);
        let c = SetupLayoutContext::explicit(&premises);
        let x = BoundMarkerGuards::read(source, &c).unwrap().readings();
        let modern = matches!(
            e,
            E::V17 | E::V19 | E::V20 | E::V22 | E::V23 | E::V24 | E::V24R1
        );
        assert_eq!(
            x.clock,
            Some(ClockReadings::Format1 {
                date: 14,
                fmt: 15,
                src: 15,
                its: if modern {
                    RawField::Present(15)
                } else {
                    RawField::NotDefinedByLayout
                },
                reserved: if modern { 0xa000_0c00 } else { 0xa000_fc00 }
            })
        );
        assert!(matches!(x.geometry, Geometry::Supported { .. }));
    }
    // SRC=None while FMT is IRIG-B: marker shape/checks remain independent.
    let (mut r, mut b, _) = reader(frame(0x11, 6, 7, &data(15, 10), None, None), false);
    r.next_packet_into(&mut b, deadline()).unwrap();
    let source = CorePacketSource::new(&b).unwrap();
    let premises = context(E::V24R1);
    let c = SetupLayoutContext::explicit(&premises);
    let x = BoundMarkerGuards::read(source, &c).unwrap().readings();
    assert_eq!(
        x.clock,
        Some(ClockReadings::Format1 {
            date: 0,
            fmt: 0,
            src: 15,
            its: RawField::Present(0),
            reserved: 0
        })
    );
    assert_eq!(x.eligibility, Eligibility::Recognized(MarkerKind::Format1));
    assert!(matches!(x.geometry, Geometry::Supported { .. }));
}
