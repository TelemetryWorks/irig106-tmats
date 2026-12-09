// Appended ONLY to a temporary copy of the actual private paged module.
// Standard fixture geometry: RCC 106-24R1 Ch11 11.2.1.1 pp.11-5–10,
// 11.2.1.4 p.11-11, 11.2.7.2 pp.11-50–51. No external capture or typed
// projection supplies the expected TEXT, which exists before admission.
pub(crate) fn replay_allocation_probe() {
    use crate::replay::{Work as ReplayWork, Workspace};
    use crate::setup_layout::{ExactSetupLayout, LayoutPremise, LayoutRequest, SetupLayoutContext};
    use crate::traversal_ingress::{Observation, TraversalIngress};
    use irig106_core::{BLOCK_BYTES, BlockPool, PacketBuf, WholePacketReader, WholePolicy};
    use std::io::{self, Cursor, ErrorKind, Write};
    use std::time::{Duration, Instant};
    fn packet(seq: u8, text: &[u8], bad: bool) -> Vec<u8> {
        let body = [&[14u8, 0, 0, 0][..], text].concat();
        let len = (24 + body.len() + 1 + 3) & !3;
        let mut b = vec![0; len];
        b[..2].copy_from_slice(&[0x25, 0xeb]);
        b[2..4].copy_from_slice(&7u16.to_le_bytes());
        b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
        b[8..12].copy_from_slice(&(body.len() as u32).to_le_bytes());
        b[12] = 9;
        b[13] = seq;
        b[14] = 1;
        b[15] = 1;
        b[24..24 + body.len()].copy_from_slice(&body);
        b[len - 1] = b[24..len - 1].iter().fold(0u8, |s, &v| s.wrapping_add(v)) ^ u8::from(bad);
        let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
            s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
        });
        b[22..24].copy_from_slice(&sum.to_le_bytes());
        b
    }
    struct Sink {
        out: [u8; 128],
        len: usize,
        calls: usize,
        stop: usize,
        cap: usize,
        kind: ErrorKind,
        oversized: bool,
        oversize_after: usize,
    }
    impl Write for Sink {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            assert!(!b.is_empty());
            self.calls += 1;
            assert!(self.calls <= 128);
            if self.oversized && self.calls > self.oversize_after {
                return Ok(b.len() + 1);
            }
            if self.len == self.stop {
                return Err(self.kind.into());
            }
            let n = b.len().min(self.cap).min(self.stop - self.len);
            self.out[self.len..self.len + n].copy_from_slice(&b[..n]);
            self.len += n;
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            panic!("no flush")
        }
    }
    // Verify both Failed and NotChecked DATA paths. Neither filters retained TEXT.
    for verify in [true, false] {
        for text in [&b"\xff\xfeA:\0;G\\SHA:0;cut"[..], &b""[..]] {
            let wire = [
                packet(0, &text[..text.len() / 2], true),
                packet(1, b"", false),
                packet(2, &text[text.len() / 2..], true),
            ]
            .concat();
            let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
            let mut reader = WholePacketReader::stream(
                Cursor::new(wire),
                WholePolicy::new()
                    .with_stream_opt_in(true)
                    .with_data_checksum_verification(verify),
                pool.clone(),
            )
            .unwrap();
            let mut buf = PacketBuf::new(pool.clone()).unwrap();
            let mut ingress = TraversalIngress::new(Some(3), Some(9));
            let premises = [LayoutPremise::caller(
                LayoutRequest::Supported(ExactSetupLayout::V24R1),
                Some(9),
                "fixture",
            )];
            let context = SetupLayoutContext::explicit(&premises);
            let mut budget = ManagedBudget::new(16 << 20);
            let mut p = Producer::admit(
                &context,
                SessionStart {
                    label: Some("synthetic"),
                },
                1,
                &mut budget,
            )
            .unwrap();
            for _ in 0..3 {
                buf.clear();
                let result =
                    reader.next_packet_into(&mut buf, Instant::now() + Duration::from_secs(10));
                let Observation::Packet(raw) = ingress.observe(&reader, &buf, &result).unwrap()
                else {
                    panic!("packet")
                };
                p.dispatch(&raw, &mut budget, &mut Work::default()).unwrap();
            }
            let result =
                reader.next_packet_into(&mut buf, Instant::now() + Duration::from_secs(10));
            let obs = ingress.observe(&reader, &buf, &result).unwrap();
            p.terminal(&obs, &mut budget, &mut Work::default()).unwrap();
            drop((reader, buf, pool));
            let r = p.revision(0).unwrap().unwrap();
            let state = r.packet_info(0).unwrap().ranges.data_checksum;
            if verify {
                assert!(matches!(
                    state,
                    irig106_core::DataChecksumState::Mismatch { width: 1, .. }
                ));
            } else {
                assert!(matches!(state, irig106_core::DataChecksumState::NotChecked));
            }
            let mut workspace =
                Workspace::admit::<revision::Revision<'_, '_>>(&mut budget).unwrap();
            budget.try_set_limit(budget.charged()).unwrap();
            let charged = budget.charged();
            let assessment = p.assessment(0, None).unwrap().to_string();
            for stop in 0..=text.len() {
                for kind in [
                    ErrorKind::Interrupted,
                    ErrorKind::WouldBlock,
                    ErrorKind::BrokenPipe,
                ] {
                    for cap in [1, 3, usize::MAX] {
                        let mut sink = Sink {
                            out: [0; 128],
                            len: 0,
                            calls: 0,
                            stop,
                            cap,
                            kind,
                            oversized: false,
                            oversize_after: 0,
                        };
                        let mut work = ReplayWork::default();
                        let (result, counts) = replay_gate::measured(|| {
                            r.replay_to(&mut sink, &mut workspace, &mut work)
                        });
                        replay_gate::zero(counts);
                        if stop == text.len() {
                            result.unwrap();
                        } else {
                            assert_eq!(result.unwrap_err().kind(), kind);
                        }
                        assert_eq!(&sink.out[..sink.len], &text[..stop]);
                        assert!(sink.calls <= text.len() + 1);
                    }
                }
            }
            if !text.is_empty() {
                for oversized in [false, true] {
                    let mut sink = Sink {
                        out: [0; 128],
                        len: 0,
                        calls: 0,
                        stop: usize::MAX,
                        cap: 0,
                        kind: ErrorKind::Other,
                        oversized,
                        oversize_after: 0,
                    };
                    let (result, c) = replay_gate::measured(|| {
                        r.replay_to(&mut sink, &mut workspace, &mut ReplayWork::default())
                    });
                    replay_gate::zero(c);
                    assert_eq!(
                        result.unwrap_err().kind(),
                        if oversized {
                            ErrorKind::InvalidData
                        } else {
                            ErrorKind::WriteZero
                        }
                    );
                    assert_eq!(sink.calls, 1);
                }
                // Invalid progress only AFTER one byte was accepted: remaining
                // < reported <= original chunk. Must return, never index/panic.
                let mut sink = Sink {
                    out: [0; 128],
                    len: 0,
                    calls: 0,
                    stop: usize::MAX,
                    cap: 1,
                    kind: ErrorKind::Other,
                    oversized: true,
                    oversize_after: 1,
                };
                let mut work = ReplayWork::default();
                let (result, counts) =
                    replay_gate::measured(|| r.replay_to(&mut sink, &mut workspace, &mut work));
                replay_gate::zero(counts);
                assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
                assert_eq!(sink.calls, 2);
                assert_eq!(&sink.out[..sink.len], &text[..1]);
                assert_eq!(work.accepted, 1);
            }
            assert_eq!(budget.charged(), charged);
            assert_eq!(p.assessment(0, None).unwrap().to_string(), assessment);
        }
    }
}
