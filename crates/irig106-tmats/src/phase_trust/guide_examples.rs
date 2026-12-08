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
    SetupStream,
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
const CASES: [Case; 10] = [
    Case {
        title: "Ordinary small packets",
        why: "A short setup packet is followed by a short time packet, and both declared DATA checksums match. The reader delivers both under its normal size allowance. The local trust checks support using the time packet as a boundary once the remaining phase requirements are met.",
        mode: Mode::Small,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "A following header confirms a large packet's end",
        why: "A deliberately oversized time packet is followed by another complete time packet. The next header corroborates the declared end of the large packet, which matters to the reader's size authorization. tmats accepts that corroboration for framing and retains its offset; the packet still exceeds the standard's printed time-packet size limit.",
        mode: Mode::Next,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "The last packet ends at checked file EOF",
        why: "The large time packet is the final packet in a stable, seek-checked source, and its declared end matches the checked file size. That supplies a known end without a following header. tmats accepts this framing evidence while keeping the Unconfirmed(ExactEof) label; this is a synthetic size-stress case, not a normal-size time packet.",
        mode: Mode::Eof,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "Large streaming delivery does not establish a seal",
        why: "The caller permits a large packet through the streaming reader, which does not perform the seek-checked corroboration used in the previous examples. Its checksum can still match. tmats keeps the bytes and StreamOptIn label but withholds framing support for a seal; it does not call the packet damaged.",
        mode: Mode::Stream,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "Future size authorizations require review",
        why: "A future core release could introduce another authorization kind. No bytes can make current core 0.3.0 emit a nonexistent enum variant, so the packets below show the ordinary baseline. The separately tested production fallback withholds an unknown future kind; no packet evidence is overwritten to manufacture that outcome.",
        mode: Mode::Future,
        data: Data::Good,
        secondary_bad: false,
    },
    Case {
        title: "Failed DATA leaves ordering visible but withholds SRCC",
        why: "Only the setup packet's stored DATA checksum is intentionally wrong. Its checked primary header still identifies Format1, so the ordering fact remains visible. tmats retains the readable SRCC=1 and failed checksum, but does not use that bit to establish update eligibility; a good following time packet cannot repair the missing proof.",
        mode: Mode::Small,
        data: Data::Bad,
        secondary_bad: false,
    },
    Case {
        title: "Not checked is unavailable, not failed",
        why: "The fixture checksum is correct, but the reader is deliberately configured not to verify DATA. This matters because matching numbers in a teaching calculation are not reader verification. tmats reports NotChecked, keeps the Format1 ordering fact, and withholds SRCC eligibility as unavailable; the following time packet declares no DATA checksum to keep this example focused on the setup packet.",
        mode: Mode::Small,
        data: Data::NotChecked,
        secondary_bad: false,
    },
    Case {
        title: "No DATA checksum was declared",
        why: "The setup header declares no DATA checksum. That is absence of an applicable check, not a successful verification and not an unchecked declared checksum. With the other local guards satisfied, tmats allows the readable first SRCC bit to count; the following time packet is checked independently.",
        mode: Mode::Small,
        data: Data::Absent,
        secondary_bad: false,
    },
    Case {
        title: "A secondary-only failure does not cover the setup bit",
        why: "The setup packet has a secondary header whose checksum is intentionally wrong; its reserved bytes are zero and its DATA checksum is good. The two checks cover different bytes. tmats retains the secondary failure separately and still allows the first SRCC bit to count, because that bit is in the DATA CSDW rather than the secondary header.",
        mode: Mode::Small,
        data: Data::Good,
        secondary_bad: true,
    },
    Case {
        title: "The first setup packet also needs framing support",
        why: "This deliberately non-conforming reader-admission stress case puts a 106-24R1 setup packet on channel 7. That placement takes core 0.3.0's ordinary soft-limit path with legacy setup allowance disabled; it is not normal conforming setup placement. The reader delivers it under StreamOptIn, and DATA is Verified with SRCC=1 still readable. tmats nevertheless withholds the positive first-bit proof because its source framing is withheld; the following short time packet on channel 8 cannot replace that source proof.",
        mode: Mode::SetupStream,
        data: Data::Good,
        secondary_bad: false,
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
        b[24..34].fill(0); // zero timestamp and reserved bytes: only checksum fails.
        b[34..36].copy_from_slice(&1u16.to_le_bytes()); // expected byte sum = 0.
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
        .with_stream_opt_in(matches!(case.mode, Mode::Stream | Mode::SetupStream));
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
        !matches!(case.data, Data::Bad | Data::NotChecked) && case.mode != Mode::SetupStream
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
        let sideband = setup.info.secondary_integrity.unwrap();
        assert!(!sideband.byte_valid());
        assert_eq!(
            (
                sideband.stored,
                sideband.byte_sum,
                sideband.word_sum,
                sideband.reserved
            ),
            (1, 0, 0, 0)
        );
    }
    assert_eq!(
        setup.framing,
        if case.mode == Mode::SetupStream {
            FramingTrust::WithheldStreamOptIn
        } else {
            FramingTrust::WithinSoft
        }
    );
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
const CH11: &str =
    "https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf";
const CH9: &str =
    "https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf";
fn reference(section: &str, location: &str, pdf_page: u16) -> String {
    format!("[IRIG 106-24R1 Chapter 11, §{section}, {location}]({CH11}#page={pdf_page})")
}
fn row(out: &mut String, lo: usize, hi: usize, field: &str, value: &str, source: &str) {
    writeln!(out, "| {lo}–{hi} | {field} | {value} | {source} |").unwrap();
}
fn table(out: &mut String) {
    out.push_str("| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |\n| --- | --- | --- | --- |\n");
}
fn breakout(out: &mut String, title: &str, start: usize, b: &[u8]) {
    let data = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
    let h = if b[14] & 0x80 != 0 { 36 } else { 24 };
    let trailer = usize::from(b[14] & 3 != 0);
    writeln!(out,"### {title}\n\nFile offset {start}, packet length {} bytes.\n\n**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by {} and {}.\n\n#### Primary header hex\n",b.len(),reference("11.2.1.1","Packet Header, p. 11-5",13),reference("11.1","General byte orientation, p. 11-1; Table 11-2, p. 11-3",9)).unwrap();
    dump(out, start, &b[..24]);
    table(out);
    for (lo, hi, name, value, section, location, page) in [
        (
            0,
            1,
            "Packet Sync Pattern",
            "25 EB = 0xEB25".to_owned(),
            "11.2.1.1 a",
            "p. 11-5",
            13,
        ),
        (
            2,
            3,
            "Channel ID",
            u16::from_le_bytes(b[2..4].try_into().unwrap()).to_string(),
            "11.2.1.1 b",
            "p. 11-5",
            13,
        ),
        (
            4,
            7,
            "Packet Length",
            format!("{} bytes, including headers/body/trailer", b.len()),
            "11.2.1.1 c",
            "pp. 11-5–6",
            13,
        ),
        (
            8,
            11,
            "Data Length",
            format!("{data} bytes; excludes filler/checksum"),
            "11.2.1.1 d",
            "p. 11-6",
            14,
        ),
        (
            12,
            12,
            "Data Type Version",
            format!(
                "0x{:02X}; listed current version for type 0x{:02X}",
                b[12], b[15]
            ),
            "11.2.1.1 e",
            "Table 11-4, p. 11-6",
            14,
        ),
        (
            13,
            13,
            "Sequence Number",
            b[13].to_string(),
            "11.2.1.1 f",
            "p. 11-8",
            16,
        ),
        (
            14,
            14,
            "Packet Flags",
            format!("0x{:02X}", b[14]),
            "11.2.1.1 g",
            "pp. 11-8–9",
            16,
        ),
        (
            14,
            14,
            "Flags bit 7",
            format!(
                "{}: secondary header {}",
                (b[14] >> 7) & 1,
                if h == 36 { "present" } else { "absent" }
            ),
            "11.2.1.1 g",
            "p. 11-8",
            16,
        ),
        (
            14,
            14,
            "Flags bits 6 / 5 / 4",
            "0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted".to_owned(),
            "11.2.1.1 g",
            "pp. 11-8–9",
            16,
        ),
        (
            14,
            14,
            "Flags bits 3–2",
            "00: Chapter 4 secondary-time selector; inactive when secondary header absent"
                .to_owned(),
            "11.2.1.1 g",
            "p. 11-9",
            17,
        ),
        (
            14,
            14,
            "Flags bits 1–0",
            if trailer == 1 {
                "01: 8-bit DATA checksum".to_owned()
            } else {
                "00: no DATA checksum".to_owned()
            },
            "11.2.1.1 g",
            "p. 11-9",
            17,
        ),
        (
            15,
            15,
            "Data Type",
            format!(
                "0x{:02X}: {}",
                b[15],
                if b[15] == 1 {
                    "Computer-Generated Data Format 1 / Setup Record"
                } else {
                    "Time Data Format 1"
                }
            ),
            "11.2.1.1 h",
            "Table 11-4, p. 11-6; field text p. 11-9",
            14,
        ),
        (
            16,
            21,
            "Relative Time Counter",
            "00 00 00 00 00 00 (fixture counter value 0)".to_owned(),
            "11.2.1.1 i",
            "p. 11-9",
            17,
        ),
        (
            22,
            23,
            "Header Checksum",
            format!(
                "stored 0x{:04X}; recomputed 0x{:04X}",
                u16::from_le_bytes(b[22..24].try_into().unwrap()),
                sum_header(b)
            ),
            "11.2.1.1 j",
            "p. 11-10",
            18,
        ),
    ] {
        row(
            out,
            start + lo,
            start + hi,
            name,
            &value,
            &reference(section, location, page),
        );
    }
    out.push('\n');
    if h == 36 {
        out.push_str("#### Secondary header hex\n\n");
        dump(out, start + 24, &b[24..36]);
        table(out);
        row(
            out,
            start + 24,
            start + 31,
            "Secondary Time",
            "00 00 00 00 00 00 00 00; Chapter 4-format fixture value 0",
            &reference("11.2.1.2 a", "Figure 11-4, p. 11-10", 18),
        );
        row(
            out,
            start + 32,
            start + 33,
            "Reserved",
            "00 00; zero as required",
            &reference("11.2.1.2 b", "p. 11-10", 18),
        );
        let expected: u16 = b[24..34].iter().map(|&v| u16::from(v)).sum();
        let stored = u16::from_le_bytes(b[34..36].try_into().unwrap());
        row(
            out,
            start + 34,
            start + 35,
            "Secondary Header Checksum",
            &format!("stored 0x{stored:04X}; recomputed byte sum 0x{expected:04X}; mismatch"),
            &reference("11.2.1.2 c", "p. 11-10", 18),
        );
        out.push('\n');
        out.push_str("**Standard says:** this checksum covers the secondary-header bytes, excluding its checksum word. The setup CSDW is outside that coverage. **tmats policy:** preserve core's selected failed reading and the alternative raw reading; do not choose a different checksum interpretation (ADR-0036 / core RDG-008).\n\n");
    }
    out.push_str("#### DATA hex\n\n");
    dump(out, start + h, &b[h..h + data]);
    table(out);
    if b[15] == 1 {
        assert_eq!(&b[h..h + 4], &[14, 1, 0, 0]);
        let sr = reference("11.2.7.2 a", "Figure 11-34, p. 11-50", 58);
        row(
            out,
            start + h,
            start + h + 3,
            "Setup CSDW",
            "0E 01 00 00; little-endian word 0x0000010E",
            &sr,
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bits 31–10",
            "Reserved = 0",
            &sr,
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bit 9: FRMT",
            "0 = Chapter 9 ASCII",
            &sr,
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bit 8: SRCC",
            "1 = setup configuration changed",
            &sr,
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bits 7–0: RCCVER",
            "0x0E = RCC 106-22; distinct from Data Type Version",
            &reference(
                "11.2.7.2 a",
                "Figure 11-34 p. 11-50; value list p. 11-51",
                58,
            ),
        );
        row(
            out,
            start + h + 4,
            start + h + data - 1,
            "TMATS text",
            "COMMENT:demo; (ASCII teaching snippet)",
            &format!("[IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3]({CH9}#page=9)"),
        );
        out.push_str("\nThe physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.\n\n");
    } else {
        let word = u32::from_le_bytes(b[h..h + 4].try_into().unwrap());
        let tr = reference(
            "11.2.3.2 a",
            "Figure 11-12 p. 11-23; field definitions pp. 11-24–25",
            31,
        );
        row(
            out,
            start + h,
            start + h + 3,
            "Time CSDW",
            &format!("{:02X?}; word 0x{word:08X}", &b[h..h + 4]),
            &tr,
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bits 31–16",
            "Reserved = 0",
            &tr,
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bits 15–12: ITS",
            "0000 = IRIG TCG freewheeling reading",
            &reference(
                "11.2.3.2 a",
                "Figure 11-12 p. 11-23; ITS definitions p. 11-24",
                32,
            ),
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bits 11–8: DATE",
            "0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero",
            &reference(
                "11.2.3.2 a",
                "Figure 11-13 and DATE definitions, p. 11-25",
                33,
            ),
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bits 7–4: FMT",
            "0x1 = IRIG-A",
            &reference("11.2.3.2 a", "FMT definitions, p. 11-25", 33),
        );
        row(
            out,
            start + h,
            start + h + 3,
            "CSDW bits 3–0: SRC",
            "0x1 = External",
            &reference("11.2.3.2 a", "SRC definitions, p. 11-25", 33),
        );
        let br = reference(
            "11.2.3.2 b",
            "Figure 11-13 p. 11-25; Table 11-16 p. 11-26",
            33,
        );
        row(
            out,
            start + h + 4,
            start + h + 5,
            "Day-format word 1",
            "00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds)",
            &br,
        );
        row(
            out,
            start + h + 6,
            start + h + 7,
            "Day-format word 2",
            "00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes)",
            &br,
        );
        row(
            out,
            start + h + 8,
            start + h + 9,
            "Day-format word 3",
            "01 00: HDn=0, TDn=0, Dn=1 (day 001)",
            &br,
        );
        out.push_str("\nThe synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.\n\n");
    }
    let fs = h + data;
    let fe = b.len() - trailer;
    out.push_str("#### Trailer annotation\n\n");
    table(out);
    if fe > fs {
        assert!(b[fs..fe].iter().all(|&v| v == 0));
        row(
            out,
            start + fs,
            start + fe - 1,
            "Filler",
            &format!(
                "{} {} of 00, exactly (compressed hex notation)",
                fe - fs,
                if fe - fs == 1 { "copy" } else { "copies" }
            ),
            &reference(
                "11.2.1.4 a",
                "filler purpose p. 11-11; permitted values p. 11-12",
                19,
            ),
        );
    }
    if trailer == 1 {
        let sum = b[h..b.len() - 1]
            .iter()
            .fold(0u8, |s, &v| s.wrapping_add(v));
        row(
            out,
            start + b.len() - 1,
            start + b.len() - 1,
            "8-bit DATA checksum",
            &format!(
                "stored {:02X}; recomputed {sum:02X}; {}",
                b[b.len() - 1],
                if sum == b[b.len() - 1] {
                    "match"
                } else {
                    "mismatch"
                }
            ),
            &reference(
                "11.2.1.4 / 11.2.1.4 b",
                "coverage p. 11-11; 8-bit field p. 11-12",
                19,
            ),
        );
    } else {
        writeln!(
            out,
            "| — | DATA checksum | Absent (zero checksum bytes); flags bits 1–0 are 00 | {} |",
            reference("11.2.1.1 g / 11.2.1.4", "pp. 11-9 / 11-11", 17)
        )
        .unwrap();
    }
    out.push_str("\n**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.\n\n");
    if b[15] == 0x11 && b.len() > 524_288 {
        writeln!(out,"**Standard size limit:** {} lists a maximum of 524,288 bytes for a time packet. This 524,292-byte stress fixture exceeds that limit by four bytes. Its reader authorization and local trust result do not assert standards conformance; it is retained to explain the owner's boundary policy.\n",reference("11.2.1 c","Table 11-3, p. 11-4",12)).unwrap();
    }
}
fn policy_reason(c: &Case) -> &'static str {
    match c.mode {
        Mode::Next => {
            "NextHeader is an accepted phase-framing authorization. The corroborating header offset remains in the original evidence; it does not insert that packet into TMATS text."
        }
        Mode::Eof => {
            "Trust C accepts the stable, seek-checked exact end while retaining Unconfirmed(ExactEof). Required phase/session and source-inventory proof is still separate."
        }
        Mode::Stream => {
            "Explicit streaming permission allows delivery, but trust C withholds its use as positive phase-framing evidence. A matching DATA checksum does not supply the missing boundary corroboration."
        }
        Mode::Future => {
            "A new authorization kind is withheld until reviewed. Current core cannot emit that future kind; the source-bound baseline and production fallback result are kept separate here."
        }
        Mode::SetupStream => {
            "DERIVED composition; not separately shown to the owner as a decision row. The later coordinator ruling was reported to the owner without objection, not explicitly approved. The coordinator ruled that Q1's framing dimension applies to any packet used in the phase proof. Together with INT-045's untrusted-first-SRCC guard, this supplies the framing requirement on the bit's source. Verified DATA does not replace source-framing support. The DATA-absent row also remains subject to all other guards."
        }
        _ => match c.data {
            Data::Bad => {
                "DERIVED ordering fact: DATA excludes the primary header, so the readable Format1 type still counts for prefix ordering (INT-045/051/034). The failed DATA qualification withholds positive SRCC proof (trust C / INT-052), without deleting text or inventing Incomplete."
            }
            Data::NotChecked => {
                "NotChecked is unavailable evidence, distinct from a failed check. tmats does not recompute the checksum to overrule core. Header ordering remains readable; the positive first-bit proof stays withheld."
            }
            Data::Absent => {
                "No declared DATA checksum means no applicable DATA check, rather than verification success. The literal bit may count when framing and the other phase guards are satisfied."
            }
            Data::Good if c.secondary_bad => {
                "The failed secondary check does not cover the setup CSDW; the applicable DATA check passes. Preserve the separate secondary finding and allow this first-bit dimension, without changing any other phase rule."
            }
            _ => {
                "All local marker dimensions and the source's framing support are satisfied. The source-bound first-bit reading is supported too. Phase eligibility, exact extent closure and record qualification still require their respective producers."
            }
        },
    }
}
fn guide() -> String {
    let mut out = String::from(
        r#"# When a time packet can close setup text

## Overview

A time seal fixes where a candidate's setup text ends so later fragments cannot be joined backward into it. This guide explains when a time packet can supply that boundary. Structural completeness, governing adoption and usable field values are assessed separately.

All examples below are **synthetic and hand-built**, not captured recordings. Their byte fixtures run through the actual core reader and source-bound tmats trust views, then snapshot-check this entire guide. Results are local trust readings, not claimed CLI output or complete record-producer demonstrations.

### Cases at a glance

Each outcome is conditional on the remaining source/session/phase guards. The first SRCC bit means the bit on the actual first fragment; a later fragment cannot repair it.

| Synthetic example | Situation | Setup SRCC proof | Following marker trust | Outcome |
| --- | --- | --- | --- | --- |
"#,
    );
    for (i, c) in CASES.iter().enumerate() {
        let srcc = if matches!(c.data, Data::Bad | Data::NotChecked) || c.mode == Mode::SetupStream
        {
            "Withheld"
        } else {
            "Supported locally"
        };
        let marker = match c.mode {
            Mode::Stream => "Withheld",
            Mode::Future => "Current baseline supported; hypothetical future withheld",
            _ => "Supported locally",
        };
        let outcome = match c.mode {
            Mode::Next => "Following header corroborates framing",
            Mode::Eof => "Checked exact EOF counts; label retained",
            Mode::Stream => "Bytes retained; no positive sealing support",
            Mode::Future => "Unknown future kind needs review",
            Mode::SetupStream => "Verified DATA does not replace setup framing",
            _ => match c.data {
                Data::Bad => "Header order stands; failed DATA blocks SRCC",
                Data::NotChecked => "Header order stands; NotChecked is unavailable",
                Data::Absent => "No DATA check declared; other guards still apply",
                _ if c.secondary_bad => "Secondary-only failure stays a separate finding",
                _ => "Local dimensions allow a boundary",
            },
        };
        writeln!(
            out,
            "| {}. {} | {} | {srcc} | {marker} | {outcome} |",
            i + 1,
            c.title,
            match c.mode {
                Mode::Next => "Large time packet + next header",
                Mode::Eof => "Large final time packet + stable EOF",
                Mode::Stream => "Large time packet + streaming permission",
                Mode::Future => "Hypothetical future authorization",
                Mode::SetupStream => "Large setup on ordinary soft-limit path",
                _ => "Short setup and time packets",
            }
        )
        .unwrap();
    }
    out.push_str(r#"
### How to read the examples

**Standard says** labels describe bytes and requirements printed in the standard. **tmats policy** labels identify owner-approved choices (the [ADR-0042 trust C tables](../adr/0042-phase-trust-c.md), approved under [ADR-0033](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md)) and derivations recorded in ADR-0042 (examples 6 and 10). The first-SRCC framing composition in example 10 is a coordinator-ruled derivation layered on the owner's generic Q1 wording, not a separate row shown to the owner. The later ruling was reported to the owner without objection, but was not explicitly approved by the owner. The examples keep all original bytes, qualifications and findings; integrity alone never makes text Incomplete (INT-034/051).

We explicitly supply a 106-24R1 packet-layout premise. RCCVER describes the compliance release of following recorded data; it does not discover that premise or select a validation basis. Most examples use setup channel 0 and time channel 7. Example 10 deliberately uses non-conforming setup placement on channel 7, with time on channel 8, to exercise core's ordinary soft-limit path without a legacy allowance. A conforming 106-17+ setup on channel 0 uses core's setup allowance; this stress case is not an ordinary conforming recording. The channel-use standard reference appears beside that example's bytes.

Offsets are decimal in tables and hexadecimal at the left of dump lines; ranges are inclusive. Structural fields are little-endian. The chosen native order of the synthetic time words is little-endian too; general packet DATA otherwise retains its native order (§11.1, p. 11-1). Long zero filler is compressed as an exact repetition count. The large time-packet examples intentionally exceed the printed 524,288-byte time-packet limit by four bytes, so they are policy stress cases, not conforming-size examples.

The printed recomputed checksums are fixture-authoring calculations. Production tmats uses core's evidence and never recalculates a checksum to turn NotChecked into Verified. All illustrated primary-header sums match; the failed rows show a bad stored checksum next to its correct arithmetic sum. The snippets are not complete compliant recordings; minimum setup attributes, configuration-change event context, physical clock lock and calendar validity are not certified here.

### Glossary

| Term | Meaning in this guide |
| --- | --- |
| CSDW | Channel-Specific Data Word: control bytes at the start of a packet's DATA. |
| SRCC | Setup Record Configuration Change: setup-CSDW bit 8. Positive update eligibility uses the actual first fragment. |
| FRMT | Setup-CSDW bit 9: 0 for Chapter 9 ASCII, 1 for XML. It differs from the time packet's FMT field. |
| RCCVER | Setup-CSDW bits 7–0: the release applying to following recorded data. It is separate from header Data Type Version and validation basis. |
| Secondary header | Optional 12-byte header after the mandatory 24-byte primary header; contains time, reserved bytes and its own checksum. |
| DATA checksum | Optional checksum over CSDW/body plus filler; it excludes both headers and itself. |
| Header checksum | Mandatory 16-bit sum of primary-header words, excluding its own word. |
| WithinSoft | Core delivered the packet within its ordinary size allowance. |
| NextHeader | Core corroborated an oversized packet's declared end with a following structural header. |
| Unconfirmed(ExactEof) | Core delivered the final packet at a stable, checked source end, without a following-header corroboration; the label stays visible. |
| StreamOptIn | The caller permitted oversized streaming delivery; trust C withholds positive phase-framing support. |
| NotChecked / Failed | NotChecked means verification was not performed; Failed means a declared check did not match. They remain distinct. |
| Ordering fact | The readable header says Format1; this alone is not a clean initial-prefix proof. |
| Phase | The initial-session or first-SRCC update context in which closure evidence is evaluated. |
| Seal | A boundary fixing the candidate text extent; it is not completeness, governing adoption or field usability. |

### Verified sources

Citations beside each breakout were checked against archived IRIG 106-24R1 PDFs, not recalled from memory. Chapter 11 SHA-256 is `0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e`; Chapter 9 SHA-256 is `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`. Printed pages differ from PDF page numbers; citation links target the PDF page. The [source audit](../research/2026-12-01-trust-guide-source-audit.md) records the inventory bindings and checked passages.

"#);
    for (i, c) in CASES.iter().enumerate() {
        writeln!(
            out,
            "## Synthetic example {}: {}\n\n{}\n",
            i + 1,
            c.title,
            c.why
        )
        .unwrap();
        let setup = packet(
            1,
            if c.mode == Mode::SetupStream { 7 } else { 0 },
            10,
            b"\x0e\x01\0\0COMMENT:demo;",
            c.data,
            c.secondary_bad,
            c.mode == Mode::SetupStream,
        );
        let time_data = [0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0]; // Day-format words 0000,0000,0001.
        let marker = packet(
            0x11,
            if c.mode == Mode::SetupStream { 8 } else { 7 },
            11,
            &time_data,
            if c.data == Data::NotChecked {
                Data::Absent
            } else {
                Data::Good
            },
            false,
            matches!(c.mode, Mode::Next | Mode::Eof | Mode::Stream),
        );
        let follower = if c.mode == Mode::Next {
            packet(0x11, 7, 12, &time_data, Data::Good, false, false)
        } else {
            Vec::new()
        };
        let mut wire = setup.clone();
        wire.extend(&marker);
        wire.extend(&follower);
        let (s, m) = reports(c, wire);
        breakout(&mut out, "Setup packet", 0, &setup);
        if c.mode == Mode::SetupStream {
            writeln!(out, "**Standard says:** {} reserves channel 0 for Format 1 setup / Format 4 streaming configuration records as of 106-17. This example deliberately places its 106-24R1 setup packet on channel 7 and is a **non-conforming reader-admission stress case**, not normal setup placement. A conforming 106-17+ setup on channel 0 uses core's setup allowance. This StreamOptIn first-setup row therefore concerns legacy/non-conforming placement or a policy where that allowance does not apply; it is not the normal conforming channel-0 path.\n", reference("11.2.1.1 b(2)", "Reserved Channel ID, p. 11-5", 13)).unwrap();
        }
        breakout(&mut out, "Following time packet", setup.len(), &marker);
        if !follower.is_empty() {
            breakout(
                &mut out,
                "Additional time packet whose header corroborates the end",
                setup.len() + marker.len(),
                &follower,
            );
        }
        out.push_str("### What tmats reports\n\n");
        writeln!(out,"| Local result | Reported reading |\n| --- | --- |\n| Per-packet Format1 header fact used for prefix ordering | `{}` |\n| First setup SRCC | `{:?}` |\n| Setup DATA trust | `{:?}` |\n| First-bit proof supported locally | `{}` |\n| Setup source framing | `{:?}` |\n| Original setup DATA evidence | `{:?}` |\n| Original setup secondary evidence | `{:?}` |\n| Following time framing | `{:?}` |\n| Marker proof supported locally | `{}` |\n| Marker DATA / secondary checks | `{:?}` / `{:?}` |\n| Original marker authorization | `{:?}` |\n",s.order,s.bit,s.checksum,s.eligible,s.framing,s.info.ranges.data_checksum,s.info.secondary_integrity,m.framing,m.supported,m.readings.data_checksum,m.readings.secondary,m.info.admission.authorization).unwrap();
        if c.mode == Mode::Future {
            writeln!(out,"Hypothetical future qualification: the separately tested production fallback is `{:?}`, supports framing `{}`. Current core reports WithinSoft for the actual baseline bytes above; no new variant or PacketInfo was fabricated.\n",unknown_authorization(),unknown_authorization().supports()).unwrap();
        }
        writeln!(out,"### Why\n\n**tmats policy:** {}\n\nProject references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.\n",policy_reason(c)).unwrap();
    }
    out.push_str("## Keeping this guide checked\n\nThe fixture builder is `crates/irig106-tmats/src/phase_trust/guide_examples.rs`. Its snapshot test builds every byte, runs the actual core reader and source-bound tmats trust views, asserts the policy outcomes, and compares this complete document. Regenerate deliberately with `TMATS_UPDATE_TRUST_GUIDE=1 cargo test -p irig106-tmats --lib generated_time_seal_guide`; ordinary tests only compare and fail on drift. The future row tests the production fallback separately; dispatch of a nonexistent future core enum cannot be exercised at this pin. Phase transitions, witness storage, actual host allocation/work gates and record qualification remain separate implementation/review steps.\n");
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
                    let mut trust = BoundSetupTrust::read(&binding, a, &context).unwrap();
                    assert!(trust.supports_srcc());
                    assert!(trust.validate_receiver(b, &context).is_err());
                    assert!(trust.validate_receiver(a, &foreign_context).is_err());
                    assert!(BoundSetupTrust::read(&binding, b, &context).is_err());
                    assert!(BoundSetupTrust::read(&binding, a, &foreign_context).is_err());
                    // Corrupt only the cached projection; the actual binding/source still validates.
                    trust.framing = FramingTrust::UnavailableFuture;
                    assert_eq!(
                        trust.validate_receiver(a, &context),
                        Err(InputError::InconsistentProjection)
                    );
                    trust.framing = FramingTrust::WithinSoft;
                    trust.checksum = SetupChecksum::NotChecked;
                    assert_eq!(
                        trust.validate_receiver(a, &context),
                        Err(InputError::InconsistentProjection)
                    );
                } else {
                    let mut trust = BoundMarkerTrust::read(a, &context).unwrap();
                    assert!(trust.supports_seal());
                    assert!(trust.validate_receiver(b, &context).is_err());
                    assert!(trust.validate_receiver(a, &foreign_context).is_err());
                    // The marker guard remains valid; only its cached framing was corrupted.
                    trust.framing = FramingTrust::UnavailableFuture;
                    assert_eq!(
                        trust.validate_receiver(a, &context),
                        Err(InputError::InconsistentProjection)
                    );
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

#[test]
fn public_core_host_replays_the_ten_guide_cases_without_fabricating_future_authorization() {
    use crate::core_host::{
        Context, Finding, Host, PacketLayout, Premise, ReadingKind, ReadingStatus,
    };
    for c in &CASES {
        let setup = packet(
            1,
            if c.mode == Mode::SetupStream { 7 } else { 0 },
            0,
            &[14, 1, 0, 0, b'A', b':', b'b', b';'],
            c.data,
            c.secondary_bad,
            c.mode == Mode::SetupStream,
        );
        let mut wire = setup;
        let time_data = [0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0];
        wire.extend(packet(
            0x11,
            9,
            0,
            &time_data,
            if c.data == Data::NotChecked {
                Data::Absent
            } else {
                Data::Good
            },
            false,
            matches!(c.mode, Mode::Next | Mode::Eof | Mode::Stream),
        ));
        if c.mode == Mode::Next {
            wire.extend(packet(0x11, 9, 1, &time_data, Data::Good, false, false));
        }
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let mut buf = PacketBuf::new(pool.clone()).unwrap();
        let policy = WholePolicy::new()
            .with_data_checksum_verification(c.data != Data::NotChecked)
            .with_stream_opt_in(matches!(c.mode, Mode::Stream | Mode::SetupStream));
        let mut reader = if matches!(c.mode, Mode::Next | Mode::Eof) {
            WholePacketReader::seek_checked(Stable(Cursor::new(wire)), policy, pool).unwrap()
        } else {
            WholePacketReader::stream(Stable(Cursor::new(wire)), policy, pool).unwrap()
        };
        let premises = [Premise::supported(
            PacketLayout::V24R1,
            None,
            "synthetic guide case",
        )];
        let context = Context::explicit(&premises);
        let mut budget = crate::ManagedBudget::new(32 << 20);
        let mut host =
            Host::admit(&context, Some("synthetic asserted start"), 2, &mut budget).unwrap();
        {
            let mut scope = host
                .try_scope(&mut reader, &mut buf, None, None, &mut budget)
                .unwrap();
            for _ in 0..2 {
                let (r, b, _) = scope.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(b, deadline());
                let mut pending = scope.project(&actual).unwrap();
                pending.try_apply(&mut budget).unwrap();
            }
        }
        let record = host.record(0).unwrap();
        let has = |kind, status| {
            record
                .evidence()
                .flat_map(|e| e.readings())
                .any(|r| r.kind() == kind && r.status() == status)
        };
        assert_eq!(
            record.has_finding(Finding::FirstSrccDataFailed),
            c.data == Data::Bad,
            "{}",
            c.title
        );
        assert_eq!(
            record.has_finding(Finding::FirstSrccDataNotChecked),
            c.data == Data::NotChecked
        );
        assert_eq!(
            record.has_finding(Finding::FirstSrccFramingWithheld),
            c.mode == Mode::SetupStream
        );
        assert_eq!(
            record.seal().is_some(),
            !matches!(c.mode, Mode::Stream | Mode::SetupStream)
        );
        // Pin the public projection, not merely the private trust decision or
        // presence of a witness: qualifiers and corroborating offsets are API.
        let mut framing_count = 0;
        let mut qualified_count = 0;
        for evidence in record.evidence() {
            for reading in evidence
                .readings()
                .filter(|r| r.kind() == ReadingKind::Framing)
            {
                framing_count += 1;
                let auth = evidence.packet_info().unwrap().admission.authorization;
                match auth {
                    irig106_core::Authorization::WithinSoft => {
                        assert_eq!(reading.status(), ReadingStatus::Passed, "{}", c.title);
                        assert!(!reading.label().contains("unconfirmed"));
                    }
                    irig106_core::Authorization::NextHeader { offset, .. } => {
                        qualified_count += 1;
                        assert_eq!(reading.status(), ReadingStatus::Passed);
                        assert_eq!(reading.offset(), Some(offset));
                        assert!(!reading.label().contains("unconfirmed"));
                    }
                    irig106_core::Authorization::StreamOptIn => {
                        qualified_count += 1;
                        assert_eq!(reading.status(), ReadingStatus::Withheld);
                    }
                    irig106_core::Authorization::Unconfirmed(
                        irig106_core::UnconfirmedReason::ExactEof,
                    ) => {
                        qualified_count += 1;
                        assert_eq!(reading.status(), ReadingStatus::Supported);
                        assert_ne!(reading.status(), ReadingStatus::Passed);
                        assert_eq!(reading.label(), "unconfirmed, last packet");
                    }
                    _ => panic!("unexpected current guide authorization: {auth:?}"),
                }
            }
        }
        assert!(framing_count > 0);
        assert_eq!(
            qualified_count > 0,
            matches!(
                c.mode,
                Mode::Next | Mode::Eof | Mode::Stream | Mode::SetupStream
            )
        );
        if c.mode == Mode::Eof {
            assert!(has(ReadingKind::Framing, ReadingStatus::Supported));
            assert!(
                record
                    .evidence()
                    .flat_map(|e| e.readings())
                    .any(|r| r.label() == "unconfirmed, last packet")
            );
            let seal = record.seal().unwrap();
            assert!(matches!(
                seal.packet_info().unwrap().admission.authorization,
                irig106_core::Authorization::Unconfirmed(irig106_core::UnconfirmedReason::ExactEof)
            ));
            assert_eq!(
                record
                    .receipt(0)
                    .unwrap()
                    .summary()
                    .unwrap()
                    .loss(crate::SetupLossClass::UnconfirmedSize)
                    .count(),
                Some(1)
            );
        }
        assert_eq!(host.managed_bytes(), Some(budget.charged()));
        // Case 5 exercises only the current baseline via the public API. Current
        // core cannot construct a future authorization; the private fallback pin
        // remains the honest, separately labelled evidence for that case.
    }
}
