//! Synthetic hand-built Chapter 10 examples. No captured recordings.
use super::*;
use crate::{
    setup_layout::{ExactSetupLayout, LayoutPremise, LayoutRequest},
    source_observation::{CoreSetupObservation, SourceLabels},
};
use irig106_core::{
    BLOCK_BYTES, BlockPool, PacketBuf, PacketInfo, SourceStamp, StableSource, WholeEvent,
    WholePacketReader, WholePolicy,
};
use std::{
    fmt::Write as _,
    io::{self, Cursor, Read, Seek, SeekFrom},
    time::{Duration, Instant},
};
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Small,
    Next,
    Eof,
    Stream,
    Future,
}
#[derive(Clone, Copy, PartialEq)]
enum Data {
    Good,
    Bad,
    NotChecked,
    Absent,
}
struct Case {
    title: &'static str,
    why: &'static str,
    mode: Mode,
    data: Data,
    secondary_bad: bool,
}
const CASES: [Case; 9] = [
    Case {
        title: "An ordinary small packet",
        why: "WithinSoft supports the framing dimension. Good setup DATA also lets the first SRCC bit count.",
        mode: Mode::Small,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "A following header confirms a large packet's end",
        why: "NextHeader supports framing; the location of that following header stays in the evidence. The extra packet below is a structural corroboration, not setup text.",
        mode: Mode::Next,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "The last packet ends exactly at checked file EOF",
        why: "Unconfirmed(ExactEof) supports framing, with that label kept. The reader checked the stable source's end; this is not an arbitrary truncated end.",
        mode: Mode::Eof,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "A caller allows a large streaming packet",
        why: "StreamOptIn keeps the delivered bytes but does not support sealing. This is a trust limitation, not a damaged-packet or malformed-input verdict.",
        mode: Mode::Stream,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "A future authorization needs review",
        why: "No current core 0.3.0 byte stream can produce a future Rust enum variant. These real-reader bytes demonstrate the ordinary baseline only. The production unknown-case fallback is separately exercised: UnavailableFuture does not support framing. No current packet or admission label is overwritten to simulate that future.",
        mode: Mode::Future,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "Failed setup DATA: order stands, SRCC proof does not",
        why: "The header still says Format1, so its ordering fact stands. The stored DATA checksum differs from the recomputed sum. The readable SRCC=1 is retained but cannot establish eligibility; the otherwise good following time packet cannot supply that missing first-fragment proof.",
        mode: Mode::Small,
        data: Data::Bad,
        secondary_bad: false,
    },
    Case {
        title: "Setup DATA was not checked",
        why: "The reader was deliberately configured not to verify DATA. The result is NotChecked / Unavailable, not Failed. Header ordering still stands, but SRCC cannot establish eligibility. The following time packet declares no DATA checksum, so it has no unchecked applicable DATA check to obscure this example.",
        mode: Mode::Small,
        data: Data::NotChecked,
        secondary_bad: false,
    },
    Case {
        title: "There is no setup DATA checksum",
        why: "Absent means no DATA checksum was declared, not a successful verification. The literal SRCC bit can count. The following time packet is still checked independently.",
        mode: Mode::Small,
        data: Data::Absent,
        secondary_bad: false,
    },
    Case {
        title: "Only the setup secondary-header checksum fails",
        why: "The secondary checksum covers secondary-header bytes, not the setup CSDW. Its failed reading remains visible as a separate finding. The setup DATA checksum is good, so SRCC can count. No alternative secondary word checksum is selected.",
        mode: Mode::Small,
        data: Data::Good,
        secondary_bad: true,
    },
];
fn sum_header(b: &[u8]) -> u16 {
    b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    })
}
// Fixture construction only: production always consumes core's checksums.
fn packet(
    kind: u8,
    channel: u16,
    seq: u8,
    data: &[u8],
    checksum: Data,
    secondary_bad: bool,
    large: bool,
) -> Vec<u8> {
    let h = if secondary_bad { 36 } else { 24 };
    let trailer = usize::from(checksum != Data::Absent);
    let len = if large {
        524_292
    } else {
        (h + data.len() + trailer + 3) & !3
    };
    let mut b = vec![0; len];
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&channel.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(data.len() as u32).to_le_bytes());
    b[12] = if kind == 0x11 {
        6
    } else if kind == 1 {
        9
    } else {
        0
    };
    b[13] = seq;
    b[14] = (u8::from(secondary_bad) * 0x80) | trailer as u8;
    b[15] = kind;
    if secondary_bad {
        b[24..34].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12]);
        b[34..36].copy_from_slice(&107u16.to_le_bytes()); // expected byte sum = 106.
    }
    b[h..h + data.len()].copy_from_slice(data);
    if trailer != 0 {
        let sum = b[h..len - 1].iter().fold(0u8, |s, &v| s.wrapping_add(v));
        b[len - 1] = sum ^ u8::from(checksum == Data::Bad);
    }
    let sum = sum_header(&b);
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
struct Stable(Cursor<Vec<u8>>);
impl Read for Stable {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.0.read(b)
    }
}
impl Seek for Stable {
    fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
        self.0.seek(p)
    }
}
impl StableSource for Stable {
    fn source_stamp(&mut self) -> io::Result<SourceStamp> {
        Ok(SourceStamp::new(self.0.get_ref().len() as u64, 1, 0))
    }
}
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(10)
}
struct SetupReport {
    info: PacketInfo,
    framing: FramingTrust,
    checksum: SetupChecksum,
    bit: RawField<bool>,
    order: bool,
    eligible: bool,
}
struct MarkerReport {
    info: PacketInfo,
    framing: FramingTrust,
    readings: MarkerReadings,
    supported: bool,
}
fn reports(case: &Case, wire: Vec<u8>) -> (SetupReport, MarkerReport) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let mut buf = PacketBuf::new(pool.clone()).unwrap();
    let policy = WholePolicy::new()
        .with_data_checksum_verification(case.data != Data::NotChecked)
        .with_stream_opt_in(case.mode == Mode::Stream);
    let mut reader = if matches!(case.mode, Mode::Eof | Mode::Next) {
        WholePacketReader::seek_checked(Stable(Cursor::new(wire)), policy, pool).unwrap()
    } else {
        WholePacketReader::stream(Stable(Cursor::new(wire)), policy, pool).unwrap()
    };
    let premises = [LayoutPremise::caller(
        LayoutRequest::Supported(ExactSetupLayout::V24R1),
        Some(0),
        "synthetic example's explicit 106-24R1 premise",
    )];
    let context = SetupLayoutContext::explicit(&premises);
    assert!(matches!(
        reader.next_packet_into(&mut buf, deadline()).unwrap(),
        Some(WholeEvent::Packet)
    ));
    let setup = {
        let source = CorePacketSource::new(&buf).unwrap();
        let raw = CoreSetupObservation::project(
            source,
            SourceLabels {
                recording: None,
                input: Some(0),
                packet_ordinal: Some(0),
            },
        )
        .unwrap();
        let binding = BoundSetupFields::bind(&raw, source, Some(&context)).unwrap();
        let trust = BoundSetupTrust::read(&binding, source, &context).unwrap();
        trust.validate_receiver(source, &context).unwrap();
        assert_eq!(binding.fields().frmt(), RawField::Present(false));
        SetupReport {
            info: source.info().clone(),
            framing: trust.framing(),
            checksum: trust.checksum(),
            bit: trust.raw_srcc(),
            order: trust.format1_ordering_fact(),
            eligible: trust.supports_srcc(),
        }
    };
    assert!(setup.order);
    assert_eq!(setup.bit, RawField::Present(true));
    assert_eq!(
        setup.eligible,
        !matches!(case.data, Data::Bad | Data::NotChecked)
    );
    assert_eq!(
        setup.checksum,
        match case.data {
            Data::Good => SetupChecksum::Verified,
            Data::Bad => SetupChecksum::Failed,
            Data::NotChecked => SetupChecksum::NotChecked,
            Data::Absent => SetupChecksum::NotApplicable,
        }
    );
    if case.secondary_bad {
        assert!(!setup.info.secondary_integrity.unwrap().byte_valid());
    }
    buf.clear();
    assert!(matches!(
        reader.next_packet_into(&mut buf, deadline()).unwrap(),
        Some(WholeEvent::Packet)
    ));
    let marker = {
        let source = CorePacketSource::new(&buf).unwrap();
        let trust = BoundMarkerTrust::read(source, &context).unwrap();
        trust.validate_receiver(source, &context).unwrap();
        MarkerReport {
            info: source.info().clone(),
            framing: trust.framing(),
            readings: trust.readings(),
            supported: trust.supports_seal(),
        }
    };
    assert_eq!(marker.supported, case.mode != Mode::Stream);
    match case.mode {
        Mode::Next => assert!(matches!(marker.framing, FramingTrust::NextHeader { .. })),
        Mode::Eof => assert_eq!(marker.framing, FramingTrust::ExactEof),
        Mode::Stream => assert_eq!(marker.framing, FramingTrust::WithheldStreamOptIn),
        _ => assert_eq!(marker.framing, FramingTrust::WithinSoft),
    }
    if case.mode == Mode::Future {
        assert!(!unknown_authorization().supports());
    }
    (setup, marker)
}
fn dump(out: &mut String, start: usize, b: &[u8]) {
    out.push_str("```text\n");
    for (n, chunk) in b.chunks(16).enumerate() {
        write!(out, "{:08X}:", start + n * 16).unwrap();
        for v in chunk {
            write!(out, " {v:02X}").unwrap();
        }
        out.push('\n');
    }
    out.push_str("```\n\n");
}
fn breakout(out: &mut String, title: &str, start: usize, b: &[u8]) {
    let data = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
    let h = if b[14] & 0x80 != 0 { 36 } else { 24 };
    let trailer = usize::from(b[14] & 3 != 0);
    writeln!(
        out,
        "### {title}\n\nFile offset {start}; {} bytes. Full primary header:\n",
        b.len()
    )
    .unwrap();
    dump(out, start, &b[..24]);
    out.push_str("| File byte offsets (inclusive) | Field | Stored value |\n| --- | --- | --- |\n");
    for (lo, hi, name, value) in [
        (0, 1, "Sync", "0xEB25 (25 EB on wire)".to_owned()),
        (
            2,
            3,
            "Channel",
            u16::from_le_bytes(b[2..4].try_into().unwrap()).to_string(),
        ),
        (4, 7, "Packet length", b.len().to_string()),
        (8, 11, "DATA length", data.to_string()),
        (
            12,
            12,
            "Header data-type revision",
            format!("0x{:02X}", b[12]),
        ),
        (13, 13, "Sequence", b[13].to_string()),
        (
            14,
            14,
            "Flags",
            format!(
                "0x{:02X}; secondary {}; DATA checksum {}",
                b[14],
                h == 36,
                if trailer == 1 { "8-bit" } else { "absent" }
            ),
        ),
        (15, 15, "Data type", format!("0x{:02X}", b[15])),
        (
            16,
            21,
            "Relative time counter",
            "00 00 00 00 00 00 (not a UTC claim)".to_owned(),
        ),
        (
            22,
            23,
            "Primary header checksum",
            format!(
                "stored 0x{:04X}; recomputed 0x{:04X}",
                u16::from_le_bytes(b[22..24].try_into().unwrap()),
                sum_header(b)
            ),
        ),
    ] {
        writeln!(out, "| {}–{} | {name} | {value} |", start + lo, start + hi).unwrap();
    }
    out.push('\n');
    if h == 36 {
        out.push_str("Secondary header (raw timestamp/reserved bytes, then checksum word):\n\n");
        dump(out, start + 24, &b[24..36]);
        let sum: u16 = b[24..34].iter().map(|&x| u16::from(x)).sum();
        writeln!(out,"Secondary checksum at {}–{}: stored 0x006B (107), recomputed byte sum 0x{sum:04X} (106). This FAILED reading is retained.\n",start+34,start+35).unwrap();
    }
    if data > 0 {
        writeln!(out, "DATA at {}–{}:\n", start + h, start + h + data - 1).unwrap();
        dump(out, start + h, &b[h..h + data]);
        if b[15] == 1 {
            writeln!(out, "| File byte offsets (inclusive) | DATA part | Meaning |\n| --- | --- | --- |\n| {}–{} | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |\n| {}–{} | TMATS text | COMMENT:demo; |\n", start+h,start+h+3,start+h+4,start+h+data-1).unwrap();
            out.push_str("Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.\n\n");
        } else if b[15] == 0x11 {
            out.push_str("Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.\n\n");
        }
    }
    let filler_start = h + data;
    let filler_end = b.len() - trailer;
    if filler_end > filler_start {
        assert!(b[filler_start..filler_end].iter().all(|&v| v == 0));
        writeln!(out,"Filler at {}–{}: **{} copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.\n",start+filler_start,start+filler_end-1,filler_end-filler_start).unwrap();
    }
    if trailer == 1 {
        let sum = b[h..b.len() - 1]
            .iter()
            .fold(0u8, |s, &v| s.wrapping_add(v));
        writeln!(out,"8-bit DATA checksum at {}: stored **{:02X}**, recomputed **{sum:02X}**. It covers CSDW/body/filler, excluding both headers and the checksum itself.\n",start+b.len()-1,b[b.len()-1]).unwrap();
    } else {
        out.push_str("No DATA checksum is declared; no checksum-success is inferred.\n\n");
    }
}
fn guide() -> String {
    let mut out = String::from(
        "# When a time packet can close setup text\n\nThese are **synthetic, hand-built Chapter 10 examples**, not captured recordings. The byte fixtures generate this document and assert tmats' actual local trust readings. They are not claimed CLI output or complete record-producer demonstrations.\n\nA time boundary closes an extent of setup text. It does not prove that the text is complete, unique, governing or usable. A full seal still needs the labelled session/phase, original source inventory and every other signed guard. Integrity alone never makes admitted available text Incomplete. Nothing below deletes, repairs or relabels original bytes or findings.\n\nA setup packet carries text. Its four-byte control word (CSDW) includes SRCC, the setup-change bit, and FRMT, the text-format bit. A readable SRCC=1 can matter only on the first fragment and does not by itself establish a seal. Here FRMT=0 means ASCII. We explicitly tell tmats which packet-format edition applies; it is not guessed from a byte in the recording.\n\nThere are three different checks: the primary-header checksum protects the header (including data type and length); a secondary-header checksum protects only that second header; a DATA checksum protects the control word, body and filler, excluding both headers. That is why a failed DATA check cannot erase the readable header ordering fact, while it can stop tmats from relying on the first SRCC bit.\n\nThe policy is [owner trust C / ADR-0042](../adr/0042-phase-trust-c.md). Physical byte/checksum citations: 106-24R1 Ch11 11.1 (little endian), primary-header fields in 11.2.1.1, secondary checksum 11.2.1.2 c, DATA checksum 11.2.1.4 p.11-11, setup CSDW 11.2.7.2 / Fig.11-34 pp.11-50–51, time Format1 11.2.3.2 / Fig.11-12/13/14 pp.11-22–24. See the [reviewed profile sources](../research/2026-12-01-representation-marker-guard-contract.md).\n\nThe printed recomputed checksums are fixture-authoring calculations that explain the bytes. Production tmats consumes core's original evidence; it never recomputes a checksum to turn NotChecked into Verified. `Present(true)` means the physically defined bit was read as 1, not that the text passed validation.\n\nReading the dumps: offsets are decimal in the tables and hexadecimal at the left of dump lines. Ranges are inclusive. Sync is numeric 0xEB25, stored as 25 EB. All primary header sums shown are good; flipping a stored sum bit would fail core's header check and would not produce the same delivered packet. The failed DATA/secondary rows show bad stored values alongside their good recomputed values.\n\nAll scenarios use an explicit 106-24R1 layout premise, setup channel 0, and following time channel 7. Oversoft time packets have only ten DATA bytes but unusually large all-zero filler to reach 524,292 bytes: deliberately unusual synthetic stress fixtures, not examples of normal time-packet size or a conformance endorsement. The stable-source adapter excludes in-place mutation; unchanged stamps cannot detect arbitrary same-size concurrent writes.\n\n`true` below means only that named local dimension supports its proof. It is not a whole-phase seal, Complete or governing result. Failed and NotChecked stay distinct. Each example retains the original authorization, DATA state and secondary reading.\n\n",
    );
    for (i, c) in CASES.iter().enumerate() {
        writeln!(out, "## {}. {}\n\n{}\n", i + 1, c.title, c.why).unwrap();
        let setup = packet(
            1,
            0,
            10,
            b"\x0e\x01\0\0COMMENT:demo;",
            c.data,
            c.secondary_bad,
            false,
        );
        let marker_data = [0x11, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let marker = packet(
            0x11,
            7,
            11,
            &marker_data,
            if c.data == Data::NotChecked {
                Data::Absent
            } else {
                Data::Good
            },
            false,
            matches!(c.mode, Mode::Next | Mode::Eof | Mode::Stream),
        );
        let follower = if c.mode == Mode::Next {
            packet(2, 7, 12, &[], Data::Absent, false, false)
        } else {
            Vec::new()
        };
        let mut wire = setup.clone();
        wire.extend(&marker);
        wire.extend(&follower);
        let (s, m) = reports(c, wire);
        writeln!(out,"**tmats local readings (asserted by the test):**\n\n- Setup header Format1 ordering fact: `{}`.\n- Readable first SRCC: `{:?}`; DATA trust: `{:?}`; first-bit proof supported: `{}`.\n- Setup framing: `{:?}`; original DATA state: `{:?}`.\n- Setup secondary evidence: `{:?}`.\n- Following time framing: `{:?}`; marker local proof supported: `{}`.\n- Following time DATA/secondary checks: `{:?}` / `{:?}`; original authorization: `{:?}`.\n",s.order,s.bit,s.checksum,s.eligible,s.framing,s.info.ranges.data_checksum,s.info.secondary_integrity,m.framing,m.supported,m.readings.data_checksum,m.readings.secondary,m.info.admission.authorization).unwrap();
        if c.mode == Mode::Future {
            writeln!(out,"**Hypothetical future case, not a current-reader outcome:** production fallback = `{:?}`, supports framing = `{}`. The normal bytes still reported WithinSoft above; the test does not fabricate a new PacketInfo or overwrite its label.\n",unknown_authorization(),unknown_authorization().supports()).unwrap();
        }
        breakout(&mut out, "Setup packet", 0, &setup);
        breakout(&mut out, "Following time packet", setup.len(), &marker);
        if !follower.is_empty() {
            breakout(
                &mut out,
                "Structural following-header corroboration only",
                setup.len() + marker.len(),
                &follower,
            );
        }
    }
    out.push_str("## Keeping this guide checked\n\nThe fixture builder is `crates/irig106-tmats/src/phase_trust/guide_examples.rs`. Its snapshot test constructs every byte, runs the real core reader and source-bound tmats trust views, asserts the policy results, and compares this entire document. To regenerate deliberately: `TMATS_UPDATE_TRUST_GUIDE=1 cargo test -p irig106-tmats --lib generated_time_seal_guide`. Ordinary test runs only compare and fail on drift. The future-authorization case tests the actual production default helper, explicitly separate from the ordinary current-reader byte outcome. Dispatch of a nonexistent future core enum variant cannot be exercised at runtime with this pin; that is not claimed coverage. Phase transitions, witness storage, actual host allocation/work gates and record classification remain separate implementation/review steps.\n");
    out
}
#[test]
fn generated_time_seal_guide_matches_actual_reader_and_tmats_results() {
    let text = guide();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/guide/time-seal-trust.md");
    if std::env::var_os("TMATS_UPDATE_TRUST_GUIDE").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        text,
        "trust guide drift: regenerate deliberately, then review bytes and results"
    );
}

fn with_source<R>(
    bytes: Vec<u8>,
    verify: bool,
    inspect: impl FnOnce(CorePacketSource<'_>) -> R,
) -> R {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let mut buf = PacketBuf::new(pool.clone()).unwrap();
    let mut reader = WholePacketReader::stream(
        Cursor::new(bytes),
        WholePolicy::new().with_data_checksum_verification(verify),
        pool,
    )
    .unwrap();
    assert!(matches!(
        reader.next_packet_into(&mut buf, deadline()).unwrap(),
        Some(WholeEvent::Packet)
    ));
    inspect(CorePacketSource::new(&buf).unwrap())
}
#[test]
fn trust_views_require_original_receiver_and_context_even_for_equal_bytes() {
    let premises = [LayoutPremise::caller(
        LayoutRequest::Supported(ExactSetupLayout::V24R1),
        None,
        "test",
    )];
    let context = SetupLayoutContext::explicit(&premises);
    let foreign_context = SetupLayoutContext::explicit(&premises);
    for setup in [false, true] {
        let bytes = if setup {
            packet(
                1,
                0,
                10,
                b"\x0e\x01\0\0COMMENT:demo;",
                Data::Good,
                false,
                false,
            )
        } else {
            packet(
                0x11,
                7,
                11,
                &[0x11, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                Data::Good,
                false,
                false,
            )
        };
        with_source(bytes.clone(), true, |a| {
            with_source(bytes, true, |b| {
                if setup {
                    let raw = CoreSetupObservation::project(
                        a,
                        SourceLabels {
                            recording: None,
                            input: None,
                            packet_ordinal: None,
                        },
                    )
                    .unwrap();
                    let binding = BoundSetupFields::bind(&raw, a, Some(&context)).unwrap();
                    let trust = BoundSetupTrust::read(&binding, a, &context).unwrap();
                    assert!(trust.supports_srcc());
                    assert!(trust.validate_receiver(b, &context).is_err());
                    assert!(trust.validate_receiver(a, &foreign_context).is_err());
                    assert!(BoundSetupTrust::read(&binding, b, &context).is_err());
                    assert!(BoundSetupTrust::read(&binding, a, &foreign_context).is_err());
                } else {
                    let trust = BoundMarkerTrust::read(a, &context).unwrap();
                    assert!(trust.supports_seal());
                    assert!(trust.validate_receiver(b, &context).is_err());
                    assert!(trust.validate_receiver(a, &foreign_context).is_err());
                }
            })
        });
    }
}
#[test]
fn srcc_zero_and_undefined_layout_are_never_positive_proofs() {
    for (edition, bit) in [
        (ExactSetupLayout::V24R1, 0),
        (ExactSetupLayout::V24R1, 1),
        (ExactSetupLayout::V05, 1),
    ] {
        let premises = [LayoutPremise::caller(
            LayoutRequest::Supported(edition),
            None,
            "test",
        )];
        let context = SetupLayoutContext::explicit(&premises);
        let data = [14, bit, 0, 0, b'A', b':', b';'];
        let bytes = packet(1, 0, 10, &data, Data::Good, false, false);
        with_source(bytes, true, |source| {
            let raw = CoreSetupObservation::project(
                source,
                SourceLabels {
                    recording: None,
                    input: None,
                    packet_ordinal: None,
                },
            )
            .unwrap();
            let binding = BoundSetupFields::bind(&raw, source, Some(&context)).unwrap();
            let trust = BoundSetupTrust::read(&binding, source, &context).unwrap();
            assert_eq!(
                trust.supports_srcc(),
                edition == ExactSetupLayout::V24R1 && bit == 1
            );
            assert!(trust.format1_ordering_fact());
        });
    }
}
#[test]
fn marker_checks_stay_independent_and_clock_channel_findings_do_not_veto() {
    let premises = [LayoutPremise::caller(
        LayoutRequest::Supported(ExactSetupLayout::V24R1),
        None,
        "test",
    )];
    let context = SetupLayoutContext::explicit(&premises);
    for case in 0..8 {
        let mut bytes = packet(
            0x11,
            if case == 6 { 0 } else { 7 },
            11,
            if case == 5 {
                &[0; 9]
            } else {
                &[0x11, 0, 0, 0, 0, 0, 0, 0, 0, 0]
            },
            if case == 1 {
                Data::Bad
            } else if case == 3 {
                Data::Absent
            } else {
                Data::Good
            },
            case == 4,
            false,
        );
        if case == 2 { /* Reader verification disabled below. */ }
        if case == 7 {
            bytes[12] = 3;
            let sum = sum_header(&bytes);
            bytes[22..24].copy_from_slice(&sum.to_le_bytes());
        }
        with_source(bytes, case != 2, |source| {
            let trust = BoundMarkerTrust::read(source, &context).unwrap();
            assert_eq!(trust.supports_seal(), matches!(case, 0 | 3 | 6));
            if case == 1 {
                assert_eq!(trust.readings().data_checksum, CheckReading::Failed);
            }
            if case == 2 {
                assert_eq!(trust.readings().data_checksum, CheckReading::Unavailable);
            }
            if case == 4 {
                assert_eq!(trust.readings().secondary, CheckReading::Failed);
            }
            if case == 6 {
                assert!(matches!(
                    trust.readings().channel_use,
                    crate::record_inputs::ChannelUse::Finding { .. }
                ));
            }
        });
    }
    for raw_src in 0..16u8 {
        let data = [0x10 | raw_src, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        with_source(
            packet(0x11, 7, 11, &data, Data::Good, false, false),
            true,
            |source| {
                assert!(
                    BoundMarkerTrust::read(source, &context)
                        .unwrap()
                        .supports_seal()
                );
            },
        );
    }
}
