use super::*;
use crate::source_observation::SourceLabels;
use irig106_core::{
    BLOCK_BYTES, BlockPool, DataChecksumState, EditionPolicy, PacketBuf, WholePacketReader,
    WholePolicy,
};
use std::{
    io::Cursor,
    time::{Duration, Instant},
};
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
fn frame(word: [u8; 4], kind: u8, version: u8, secondary: bool, large: bool) -> Vec<u8> {
    let h = if secondary { 36 } else { 24 };
    let text = if large { BLOCK_BYTES + 17 } else { 4 };
    let data = 4 + text;
    let len = (h + data + 1 + 3) & !3;
    let mut b = vec![0xa5; len];
    b[..24].fill(0);
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&7u16.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(data as u32).to_le_bytes());
    b[12] = version;
    b[13] = 255;
    b[14] = if secondary { 0x81 } else { 1 };
    b[15] = kind;
    if secondary {
        b[24..36].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12, 107, 0]);
    }
    b[h..h + 4].copy_from_slice(&word);
    b[h + 4..h + 8].copy_from_slice(b"X:y;");
    b[len - 1] = b[h..len - 1].iter().fold(0u8, |s, &x| s.wrapping_add(x)) ^ 1;
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
fn reader(
    bytes: Vec<u8>,
    policy: EditionPolicy,
    verify: bool,
) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let buf = PacketBuf::new(pool.clone()).unwrap();
    let r = WholePacketReader::stream(
        Cursor::new(bytes),
        WholePolicy::new()
            .with_edition(policy)
            .with_stream_opt_in(true)
            .with_data_checksum_verification(verify),
        pool.clone(),
    )
    .unwrap();
    (r, buf, pool)
}
fn raw(p: CorePacketSource<'_>) -> CoreSetupObservation<'_> {
    CoreSetupObservation::project(
        p,
        SourceLabels {
            recording: Some(0),
            input: Some(7),
            packet_ordinal: Some(1000),
        },
    )
    .unwrap()
}
use ExactSetupLayout as E;
use RawField::{NotDefinedByLayout as ND, Present as P};
const EXPECTED: [(E, bool, Option<VersionFieldName>, &str, &str, &str); 14] = [
    (
        E::V04,
        false,
        None,
        "10.6.7.1 / 10.6.7.2.2",
        "10-34",
        "10-48",
    ),
    (E::V05, false, None, "10.6.7.2", "10-34b", "10-55"),
    (
        E::V07,
        false,
        Some(VersionFieldName::Ch10Ver),
        "10.6.7.2 a",
        "10-50",
        "10-71--72",
    ),
    (
        E::V09,
        true,
        Some(VersionFieldName::Ch10Ver),
        "10.6.7.2 a",
        "10-50",
        "10-67--68",
    ),
    (
        E::V11,
        true,
        Some(VersionFieldName::Ch10Ver),
        "10.6.7.2 a",
        "10-54",
        "10-67--68",
    ),
    (
        E::V13,
        true,
        Some(VersionFieldName::Ch10Ver),
        "10.6.7.2 a",
        "10-36",
        "10-66--67",
    ),
    (
        E::V15,
        true,
        Some(VersionFieldName::Ch10Ver),
        "10.6.7.2 a",
        "10-36",
        "10-63--64",
    ),
    (
        E::V17,
        true,
        Some(VersionFieldName::RccVer),
        "11.2.7.2 a",
        "11-31",
        "11-44--45",
    ),
    (
        E::V19,
        true,
        Some(VersionFieldName::RccVer),
        "11.2.7.2 a",
        "11-32",
        "11-46--47",
    ),
    (
        E::V20,
        true,
        Some(VersionFieldName::RccVer),
        "11.2.7.2 a",
        "11-32",
        "11-46--47",
    ),
    (
        E::V22,
        true,
        Some(VersionFieldName::RccVer),
        "11.2.7.2 a",
        "11-34",
        "11-50--51",
    ),
    (
        E::V23,
        true,
        Some(VersionFieldName::RccVer),
        "11.2.7.2 a",
        "11-34",
        "11-50--51",
    ),
    (
        E::V24,
        true,
        Some(VersionFieldName::RccVer),
        "11.2.7.2 a",
        "11-34",
        "11-50--51",
    ),
    (
        E::V24R1,
        true,
        Some(VersionFieldName::RccVer),
        "11.2.7.2 a",
        "11-34",
        "11-50--51",
    ),
];
#[test]
fn exact_sources_literal_fields_and_reserved_evidence_match_all_fourteen_layouts() {
    let (mut r, mut buf, _) = reader(
        frame([7, 3, 0xb2, 0xa1], 1, 255, true, false),
        EditionPolicy::Unknown(42),
        true,
    );
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let raw = raw(source);
    let original = raw.observation();
    for (edition, has_format, name, section, figure, pages) in EXPECTED {
        let premises = [LayoutPremise::caller(
            LayoutRequest::Supported(edition),
            Some(7),
            "selected context",
        )];
        let context = SetupLayoutContext::explicit(&premises);
        let fields = BoundSetupFields::bind(&raw, source, Some(&context)).unwrap();
        assert_eq!(fields.descriptor().edition(), edition);
        let src = fields.descriptor().source();
        assert_eq!(
            (src.section, src.figure, src.printed_pages),
            (section, figure, pages)
        );
        assert_eq!(src.sha256.len(), 64);
        assert!(!src.byte_order.is_empty());
        assert_eq!(fields.fields().version_name(), name);
        assert_eq!(
            fields.fields().version(),
            if name.is_some() { P(7) } else { ND }
        );
        assert_eq!(
            fields.fields().srcc(),
            if name.is_some() { P(true) } else { ND }
        );
        assert_eq!(
            fields.fields().frmt(),
            if has_format { P(true) } else { ND }
        );
        let expected_reserved = if name.is_none() {
            0xa1b20307
        } else if !has_format {
            0xa1b20200
        } else {
            0xa1b20000
        };
        assert_eq!(fields.fields().reserved_bits(), expected_reserved);
        assert_eq!(fields.word_span(), Span::new(36, 4, 48).unwrap());
        assert!(std::ptr::eq(fields.raw(), &raw));
        assert!(std::ptr::eq(fields.context(), &context));
        assert_eq!(
            context.label(),
            "explicit packet-format context premise; not authenticated edition discovery"
        );
        assert_eq!(context.premises()[0].input_key(), Some(7));
        assert_eq!(context.premises()[0].label(), "selected context");
        fields.validate_receiver(source, &context).unwrap();
        assert_eq!(raw.observation(), original);
    }
    for (i, (a, ..)) in EXPECTED.iter().enumerate() {
        for (b, ..) in EXPECTED.iter().skip(i + 1) {
            assert!(!std::ptr::eq(a.descriptor(), b.descriptor()));
            assert_ne!(
                a.descriptor().source().sha256,
                b.descriptor().source().sha256
            );
        }
    }
}
#[test]
fn raw_fields_cover_every_low_byte_one_hot_bit_flags_and_absent_fields() {
    for (edition, has_format, name, ..) in EXPECTED {
        for low in 0u8..=255 {
            for flags in [0, 1, 2, 3] {
                let v = decode(edition.descriptor(), [low, flags, 0xb2, 0xa1]);
                assert_eq!(v.version(), if name.is_some() { P(low) } else { ND });
                assert_eq!(
                    v.srcc(),
                    if name.is_some() {
                        P(flags == 1 || flags == 3)
                    } else {
                        ND
                    }
                );
                assert_eq!(v.frmt(), if has_format { P(flags >= 2) } else { ND });
                assert_eq!(v.version_name(), name);
            }
        }
        for bit in 0..32 {
            let word = 1u32 << bit;
            let v = decode(edition.descriptor(), word.to_le_bytes());
            assert_eq!(
                v.version(),
                if name.is_some() {
                    P(if bit < 8 { 1u8 << bit } else { 0 })
                } else {
                    ND
                }
            );
            assert_eq!(v.srcc(), if name.is_some() { P(bit == 8) } else { ND });
            assert_eq!(v.frmt(), if has_format { P(bit == 9) } else { ND });
            let defined = (name.is_some() && bit <= 8) || (has_format && bit == 9);
            assert_eq!(v.reserved_bits(), if defined { 0 } else { word });
        }
        let zero = decode(edition.descriptor(), [0; 4]);
        assert_eq!(zero.version(), if name.is_some() { P(0) } else { ND });
        assert_eq!(zero.srcc(), if name.is_some() { P(false) } else { ND });
        assert_eq!(zero.frmt(), if has_format { P(false) } else { ND });
    }
    let old = decode(E::V07.descriptor(), [7, 3, 0, 0]);
    assert_eq!(
        (old.version(), old.srcc(), old.frmt(), old.reserved_bits()),
        (P(7), P(true), ND, 512)
    );
    let modern = decode(E::V24R1.descriptor(), [14, 3, 0, 0]);
    assert_eq!(
        (
            modern.version(),
            modern.srcc(),
            modern.frmt(),
            modern.reserved_bits()
        ),
        (P(14), P(true), P(true), 0)
    );
    for e in [E::V04, E::V05] {
        let v = decode(e.descriptor(), [255; 4]);
        assert_eq!(
            (v.version(), v.srcc(), v.frmt(), v.reserved_bits()),
            (ND, ND, ND, u32::MAX)
        );
    }
    assert_eq!(VersionFieldName::Ch10Ver.label(), "CH10VER");
    assert_eq!(VersionFieldName::RccVer.label(), "RCCVER");
}
#[test]
fn missing_unsupported_and_conflicting_contexts_withhold_without_guessing() {
    let (mut r, mut buf, _) = reader(
        frame([14, 3, 0, 0], 1, 3, false, false),
        EditionPolicy::Irig106_24R1,
        true,
    );
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let raw = raw(source);
    assert!(matches!(
        BoundSetupFields::bind(&raw, source, None),
        Err(LayoutReadError::MissingContext)
    ));
    let empty = SetupLayoutContext::explicit(&[]);
    assert!(matches!(
        BoundSetupFields::bind(&raw, source, Some(&empty)),
        Err(LayoutReadError::MissingContext)
    ));
    let unsupported = [LayoutPremise::caller(
        LayoutRequest::Unsupported(12345),
        None,
        "unknown",
    )];
    let ctx = SetupLayoutContext::explicit(&unsupported);
    assert!(matches!(
        BoundSetupFields::bind(&raw, source, Some(&ctx)),
        Err(LayoutReadError::Unsupported {
            position: 0,
            raw: 12345
        })
    ));
    let claims = [
        LayoutPremise::caller(LayoutRequest::Supported(E::V19), Some(1), "one"),
        LayoutPremise::caller(LayoutRequest::Supported(E::V20), Some(1), "two"),
    ];
    let conflict = SetupLayoutContext::explicit(&claims);
    assert!(matches!(
        BoundSetupFields::bind(&raw, source, Some(&conflict)),
        Err(LayoutReadError::Conflicting {
            first: 0,
            second: 1
        })
    ));
    assert!(std::ptr::eq(conflict.premises(), claims.as_slice()));
    assert_eq!(conflict.premises().len(), 2);
    let claims = [
        LayoutPremise::caller(LayoutRequest::Supported(E::V07), None, "first"),
        LayoutPremise::caller(LayoutRequest::Supported(E::V07), None, "second"),
    ];
    let same = SetupLayoutContext::explicit(&claims);
    let read = BoundSetupFields::bind(&raw, source, Some(&same)).unwrap();
    assert_eq!(read.fields().frmt(), ND);
    assert_eq!(same.premises().len(), 2);
    assert_eq!(
        (
            raw.observation().fields.format,
            raw.observation().fields.rccver
        ),
        (None, None)
    );
    let (mut r, mut buf, _) = reader(
        frame([14, 3, 0, 0], 17, 9, false, false),
        EditionPolicy::Unknown(99),
        true,
    );
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let non_setup = raw_projection(p);
    assert!(matches!(
        BoundSetupFields::bind(&non_setup, p, Some(&same)),
        Err(LayoutReadError::NotSetup { actual: 17 })
    ));
    assert_eq!(non_setup.observation().raw_csdw, None);
}
fn raw_projection(p: CorePacketSource<'_>) -> CoreSetupObservation<'_> {
    raw(p)
}
#[test]
fn source_and_context_identity_revalidate_before_any_field_can_be_consumed() {
    let bytes = frame([14, 3, 0, 0], 1, 9, true, false);
    let (mut r, mut b, _) = reader(bytes.clone(), EditionPolicy::Irig106_24R1, true);
    r.next_packet_into(&mut b, deadline()).unwrap();
    let p = CorePacketSource::new(&b).unwrap();
    let raw = raw(p);
    let (mut fr, mut fb, _) = reader(bytes, EditionPolicy::Irig106_24R1, true);
    fr.next_packet_into(&mut fb, deadline()).unwrap();
    let foreign = CorePacketSource::new(&fb).unwrap();
    let premises = [LayoutPremise::caller(
        LayoutRequest::Supported(E::V24R1),
        Some(7),
        "same",
    )];
    let context = SetupLayoutContext::explicit(&premises);
    let other = SetupLayoutContext::explicit(&premises);
    let fields = BoundSetupFields::bind(&raw, p, Some(&context)).unwrap();
    assert!(matches!(
        BoundSetupFields::bind(&raw, foreign, None),
        Err(LayoutReadError::Projection(_))
    ));
    assert!(matches!(
        fields.validate_receiver(foreign, &context),
        Err(LayoutReadError::Projection(_))
    ));
    assert!(matches!(
        fields.validate_receiver(p, &other),
        Err(LayoutReadError::ContextMismatch)
    ));
    for fault in 0..5 {
        let mut v = BoundSetupFields::bind(&raw, p, Some(&context)).unwrap();
        match fault {
            0 => v.fields.version = ND,
            1 => v.fields.frmt = ND,
            2 => v.fields.reserved = 1,
            3 => v.word_span = Span::new(36, 3, 48).unwrap(),
            _ => v.descriptor = E::V22.descriptor(),
        }
        assert!(matches!(
            v.validate_receiver(p, &context),
            Err(LayoutReadError::InconsistentBinding)
        ));
    }
    fields.validate_receiver(p, &context).unwrap();
}
#[test]
fn secondary_two_span_and_integrity_evidence_are_original_and_ledger_unchanged() {
    for verify in [true, false] {
        let (mut r, mut b, pool) = reader(
            frame([0, 2, 255, 128], 1, 255, true, true),
            EditionPolicy::Unknown(77),
            verify,
        );
        r.next_packet_into(&mut b, deadline()).unwrap();
        let p = CorePacketSource::new(&b).unwrap();
        let raw = raw(p);
        assert_eq!(p.data_spans().count(), 2);
        let premises = [LayoutPremise::caller(
            LayoutRequest::Supported(E::V09),
            None,
            "",
        )];
        let ctx = SetupLayoutContext::explicit(&premises);
        let mut ledger = crate::ManagedBudget::new(7);
        ledger.try_add(7).unwrap();
        let before = format!("{:?}", pool.stats().unwrap());
        let fields = BoundSetupFields::bind(&raw, p, Some(&ctx)).unwrap();
        assert_eq!(
            (
                fields.fields().version(),
                fields.fields().srcc(),
                fields.fields().frmt(),
                fields.fields().reserved_bits()
            ),
            (P(0), P(false), P(true), 0x80ff0000)
        );
        assert_eq!(
            fields.word_span(),
            Span::new(36, 4, p.packet_facts().packet_length() as usize).unwrap()
        );
        let original = fields.raw().source();
        assert!(std::ptr::eq(original.info(), p.info()));
        let sec = original.info().secondary_integrity.unwrap();
        assert!(!sec.byte_valid());
        assert!(!sec.word_valid());
        if verify {
            assert!(matches!(
                original.info().ranges.data_checksum,
                DataChecksumState::Mismatch { .. }
            ));
        } else {
            assert_eq!(
                original.info().ranges.data_checksum,
                DataChecksumState::NotChecked
            );
        }
        assert_eq!(format!("{:?}", pool.stats().unwrap()), before);
        assert_eq!(ledger.charged(), 7);
        let debug = format!("{fields:?}");
        assert!(debug.len() < 1000);
        assert!(!debug.contains("X:y;"));
        fields.validate_receiver(p, &ctx).unwrap();
    }
}
