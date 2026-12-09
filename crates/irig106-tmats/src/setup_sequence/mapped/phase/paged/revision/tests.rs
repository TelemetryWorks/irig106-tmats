use super::super::super::tests::{Stream, frame, in_context, setup, time};
use super::*;
use crate::setup_layout::ExactSetupLayout;
use crate::work_counter::FreezeAudit;
use crate::{FramedRegions, ManagedBudget};
use std::time::{Duration, Instant};

// Independent assembled-coordinate oracle: start with ORIGINAL per-pair maps,
// accumulating original byte lengths, never the revision Maps/receipt offsets.
fn assert_revision_maps<'a>(
    r: &Revision<'a, '_>,
    span: Span,
    actual: impl Iterator<Item = SetupMappedRange<'a>>,
) {
    let mut expected = Vec::new();
    let mut base = 0;
    for (ordinal, pair) in r.pairs().enumerate() {
        let len = pair.fragment().text_bytes().len();
        let end = base + len;
        let lo = base.max(span.start());
        let hi = end.min(span.start() + span.len());
        if lo < hi {
            for mut m in pair
                .provenance()
                .map_range(Span::new(lo - base, hi - lo, len).unwrap())
                .unwrap()
            {
                m.assembled =
                    Span::new(base + m.assembled.start(), m.assembled.len(), r.text_len()).unwrap();
                m.fragment_ordinal = ordinal;
                expected.push(m);
            }
        }
        base = end;
    }
    assert_eq!(base, r.text_len());
    let actual: Vec<_> = actual.collect();
    let mut next = span.start();
    for m in &actual {
        assert_eq!(
            m.assembled.start(),
            next,
            "assembled pieces must tile the requested OWNER span"
        );
        assert!(!m.assembled.is_empty());
        next += m.assembled.len();
    }
    assert_eq!(next, span.start() + span.len());
    assert_eq!(
        actual, expected,
        "all coordinates, packet spans, ordinals, origins and blocks"
    );
}

fn root<'c>(c: &'c SetupLayoutContext<'c>, n: usize, b: &mut ManagedBudget) -> Producer<'c> {
    Producer::admit(
        c,
        SessionStart {
            label: Some("synthetic asserted start"),
        },
        n,
        b,
    )
    .unwrap()
}
fn frozen(p: &Producer<'_>) -> Vec<usize> {
    (0..p.owner_count())
        .filter(|&id| get(&p.owners, id).unwrap().mapped.frozen().is_some())
        .collect()
}
fn ready_before_borrow(p: &Producer<'_>, expected: &[usize]) {
    assert_eq!(
        frozen(p),
        expected,
        "inspect stored descriptors BEFORE any revision getter"
    );
    for &id in expected {
        let o = get(&p.owners, id).unwrap();
        let d = o.mapped.frozen().unwrap();
        assert_eq!(d.owner, id);
        assert_eq!(d.pairs, o.mapped.pair_count());
        assert_eq!(d.receipts, o.mapped.receipt_count());
        assert_eq!(d.frames.extent(), o.mapped.text_len());
        assert_eq!(d.frames, o.mapped.frames().frozen_facts().unwrap());
    }
}
fn audit(result: (usize, usize, usize, bool), expected: usize) {
    let (work, writes, commits, bad) = result;
    assert_eq!(
        writes, expected,
        "actual store writes, not planned intentions"
    );
    assert!(!bad, "publication must follow the ONE successful commit");
    if expected > 0 {
        assert_eq!(commits, 1)
    }
    let l = usize::BITS as usize / 4 + 1;
    let coefficient = (26 + l) / (l + 1); // 12 prepare + 13 validation + 1 store write.
    assert!(
        work <= coefficient * expected * (l + 1),
        "freeze work {work}, f={expected}"
    );
    assert_eq!(
        work,
        26 * expected,
        "exact metadata cost pins constant re-walks too"
    );
}
fn packet(s: &mut Stream, p: &mut Producer<'_>, b: &mut ManagedBudget, expected_writes: usize) {
    s.packet(|raw| {
        let count = FreezeAudit::start();
        p.dispatch(raw, b, &mut Work::default()).unwrap();
        audit(count.finish(), expected_writes);
    });
    assert_eq!(b.charged(), super::super::tests::inventory(p));
}
fn terminal(s: &mut Stream, p: &mut Producer<'_>, b: &mut ManagedBudget, expected_writes: usize) {
    let actual = s
        .reader
        .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
    let o = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
    let count = FreezeAudit::start();
    p.terminal(&o, b, &mut Work::default()).unwrap();
    audit(count.finish(), expected_writes);
    assert_eq!(b.charged(), super::super::tests::inventory(p));
}
/// Interpretations: INT-034, INT-045, INT-048
#[test]
fn freeze_seals_publish_all_descriptors_at_the_boundary_before_any_borrow() {
    in_context(ExactSetupLayout::V24R1, |c| {
        // An initial marker precedes text: subsequent records are Update phases.
        let mut s = Stream::new(
            [
                time(9, 0),
                setup(7, 0, 1, b"A:b:c;;BROKEN;Z:"),
                setup(8, 0, 1, b""),
                time(9, 1),
                frame(55, 0, 2, &[], false, false),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 2, &mut b);
        for _ in 0..3 {
            packet(&mut s, &mut p, &mut b, 0)
        }
        ready_before_borrow(&p, &[]);
        b.try_set_limit(b.charged()).unwrap();
        packet(&mut s, &mut p, &mut b, 2);
        ready_before_borrow(&p, &[0, 1]);
        let snapshot: Vec<_> = (0..2)
            .map(|i| *get(&p.owners, i).unwrap().mapped.frozen().unwrap())
            .collect();
        packet(&mut s, &mut p, &mut b, 0);
        terminal(&mut s, &mut p, &mut b, 0);
        terminal(&mut s, &mut p, &mut b, 0);
        ready_before_borrow(&p, &[0, 1]);
        assert_eq!(
            (0..2)
                .map(|i| *get(&p.owners, i).unwrap().mapped.frozen().unwrap())
                .collect::<Vec<_>>(),
            snapshot
        );
        let a = p.revision(0).unwrap().unwrap();
        let z = p.revision(1).unwrap().unwrap();
        assert!(!a.same_revision(&z));
        assert_eq!(a.owner(), 0);
        assert_eq!(z.text_len(), 0);
        assert_eq!(format!("{a:?}"), "Revision { owner: 0, bytes: 16, .. }");
    });
}
#[test]
fn freeze_terminal_includes_both_superseded_unsealed_owners_and_empty_pairs() {
    for noise in [false, true] {
        for first in [b"A:b;".as_slice(), b""] {
            for second in [b"C:d;".as_slice(), b""] {
                in_context(ExactSetupLayout::V24R1, |c| {
                    let mut bytes = [setup(7, 0, 0, first), setup(7, 2, 0, second)].concat();
                    if noise {
                        bytes.extend([0; 40]);
                    }
                    let mut s = Stream::new(bytes, true);
                    let mut b = ManagedBudget::new(16 << 20);
                    let mut p = root(c, 2, &mut b);
                    packet(&mut s, &mut p, &mut b, 0);
                    packet(&mut s, &mut p, &mut b, 0);
                    assert_eq!(p.active_count(), 2);
                    assert_eq!(p.owner_count(), 2);
                    ready_before_borrow(&p, &[]);
                    for id in 0..2 {
                        assert!(p.revision(id).unwrap().is_none());
                        assert!(get(&p.owners, id).unwrap().phase.seal.is_none())
                    }
                    b.try_set_limit(b.charged()).unwrap();
                    terminal(&mut s, &mut p, &mut b, 2);
                    ready_before_borrow(&p, &[0, 1]);
                    assert_eq!(p.active_count(), 0);
                    let old = p.revision(0).unwrap().unwrap();
                    let new = p.revision(1).unwrap().unwrap();
                    assert!(!old.same_revision(&new));
                    assert_eq!((old.pair_count(), new.pair_count()), (1, 1));
                    assert_eq!(
                        old.cursor()
                            .flat_map(|(_, b)| b.iter().copied())
                            .collect::<Vec<_>>(),
                        first
                    );
                    assert_eq!(
                        new.cursor()
                            .flat_map(|(_, b)| b.iter().copied())
                            .collect::<Vec<_>>(),
                        second
                    );
                    terminal(&mut s, &mut p, &mut b, 0);
                    ready_before_borrow(&p, &[0, 1]);
                });
            }
        }
    }
}
/// Interpretations: INT-034, INT-035, INT-037
#[test]
fn freeze_fragment_seams_have_literal_regions_original_ranges_and_maps() {
    let text = b"A:b:c;;BROKEN;Z:";
    // Every two-way cut plus all single-byte fragments, with empty contributors.
    let mut partitions: Vec<Vec<&[u8]>> = (0..=text.len())
        .map(|cut| vec![&text[..cut], b"", &text[cut..]])
        .collect();
    partitions.push(text.chunks(1).flat_map(|b| [b, b"".as_slice()]).collect());
    // Every partition of the literal corpus (not only sampled cuts). Extra
    // empty contributors above exercise retained zero-byte receipt boundaries.
    for mask in 0..1usize << (text.len() - 1) {
        let mut parts = Vec::new();
        let mut start = 0;
        for end in 1..text.len() {
            if mask & (1 << (end - 1)) != 0 {
                parts.push(&text[start..end]);
                start = end;
            }
        }
        parts.push(&text[start..]);
        partitions.push(parts);
    }
    for (encoding, parts) in partitions.into_iter().enumerate() {
        in_context(ExactSetupLayout::V24R1, |c| {
            let mut wire = Vec::new();
            for (n, b) in parts.iter().enumerate() {
                wire.extend(setup(7, n as u8, 0, b));
            }
            let mut s = Stream::new(wire, true);
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 1, &mut b);
            for _ in &parts {
                packet(&mut s, &mut p, &mut b, 0)
            }
            terminal(&mut s, &mut p, &mut b, 1);
            ready_before_borrow(&p, &[0]);
            let r = p.revision(0).unwrap().unwrap();
            assert_eq!(r.pair_count(), parts.len());
            assert_eq!(r.pairs().count(), parts.len());
            let frames: Vec<_> = r.items().map(|i| i.region()).collect();
            assert_eq!(frames, FramedRegions::new(text).collect::<Vec<_>>());
            assert_eq!(frames.len(), 4);
            assert_eq!(frames[0].value_span().unwrap().len(), 3);
            assert!(frames[3].colon_span().is_none());
            for (n, item) in r.items().enumerate() {
                assert_eq!(item.ordinal(), n);
                let span = item.region().raw_span();
                let raw: Vec<_> = item.raw().flatten().copied().collect();
                assert_eq!(raw, &text[span.start()..span.start() + span.len()]);
                assert_revision_maps(&r, span, item.map_raw());
                let maps: Vec<_> = item.map_raw().collect();
                assert_eq!(
                    maps.iter().map(|m| m.assembled.len()).sum::<usize>(),
                    span.len()
                );
                for m in maps {
                    assert!(m.fragment_ordinal < parts.len());
                    assert_eq!(
                        m.observation.origin.packet_ordinal,
                        Some(m.fragment_ordinal as u64)
                    );
                }
            }
            for span in [
                Span::new(0, text.len(), text.len()).unwrap(),
                Span::new(1, text.len() - 2, text.len()).unwrap(),
            ] {
                assert_revision_maps(&r, span, r.map_range(span).unwrap());
            }
            let mut offset = 0;
            let expected: Vec<_> = parts
                .iter()
                .filter_map(|bytes| {
                    let start = offset;
                    offset += bytes.len();
                    (!bytes.is_empty()).then_some((start, *bytes))
                })
                .collect();
            let mut cursor = r.cursor();
            assert_eq!(
                cursor.by_ref().collect::<Vec<_>>(),
                expected,
                "cursor skips empty contributors, with exact byte offsets; pairs/receipts retain them"
            );
            assert!(cursor.next().is_none());
            assert!(cursor.next().is_none());
            let ptrs: Vec<_> = r
                .pairs()
                .flat_map(|p| {
                    let b = p.fragment().text_bytes();
                    (0..b.len()).map(move |i| b[i..].as_ptr())
                })
                .collect();
            for lo in 0..=if encoding <= text.len() + 1 {
                text.len()
            } else {
                0
            } {
                for hi in lo..=text.len() {
                    let got: Vec<_> = r
                        .text_range(Span::new(lo, hi - lo, text.len()).unwrap())
                        .unwrap()
                        .flat_map(|b| (0..b.len()).map(move |i| b[i..].as_ptr()))
                        .collect();
                    assert_eq!(got, ptrs[lo..hi]);
                    if encoding <= text.len() + 1 {
                        let span = Span::new(lo, hi - lo, text.len()).unwrap();
                        assert_revision_maps(&r, span, r.map_range(span).unwrap());
                    }
                }
            }
            assert!(
                r.text_range(Span::new(0, text.len() + 1, text.len() + 1).unwrap())
                    .is_err()
            );
            assert!(
                r.map_range(Span::new(0, text.len() + 1, text.len() + 1).unwrap())
                    .is_err()
            );
            assert!(r.item(r.region_count()).is_none());
        });
    }
}
#[test]
fn freeze_work_after_long_text_receipt_frame_and_suffix_histories_is_constant() {
    fn run(n: usize, text: &[u8]) -> (usize, usize, usize, bool) {
        in_context(ExactSetupLayout::V24R1, |c| {
            let mut bytes = Vec::new();
            for i in 0..n {
                bytes.extend(setup(7, i as u8, 0, text));
            }
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(128 << 20);
            let mut p = root(c, 1, &mut b);
            for _ in 0..n {
                packet(&mut s, &mut p, &mut b, 0)
            }
            let actual = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
            let o = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
            b.try_set_limit(b.charged()).unwrap();
            let count = FreezeAudit::start();
            p.terminal(&o, &mut b, &mut Work::default()).unwrap();
            let got = count.finish();
            audit(got, 1);
            ready_before_borrow(&p, &[0]);
            got
        })
    }
    let small = run(4, b"A:b;");
    assert_eq!(small, run(4000, b"A:b;"));
    assert_eq!(small, run(1, &vec![b'x'; 400_000]));
    assert_eq!(small, run(4000, b""));
}

#[test]
fn freeze_last_target_refusal_unwind_and_final_snapshot_tampering_are_atomic() {
    use crate::producer_delivery::{DeliveryError, DeliveryScope};
    use irig106_core::WholeEvent;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    in_context(ExactSetupLayout::V24R1, |c| {
        for end in [false, true] {
            let mut wire = [time(9, 0), setup(7, 0, 1, b"A:b;"), setup(8, 0, 1, b"")].concat();
            if !end {
                wire.extend(time(9, 1));
            }
            let mut s = Stream::new(wire, true);
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 2, &mut b);
            let scope_charge =
                DeliveryScope::<std::io::Cursor<Vec<u8>>, Producer<'_>>::control_bytes().unwrap();
            let mut scope = DeliveryScope::admit(
                &mut s.reader,
                &mut s.buf,
                &mut p,
                (Some(3), Some(9)),
                &mut b,
            )
            .unwrap();
            for _ in 0..3 {
                let access = scope.read_access().unwrap();
                let actual = access
                    .reader
                    .next_packet_into(access.packet, Instant::now() + Duration::from_secs(5));
                assert!(matches!(actual, Ok(Some(WholeEvent::Packet))));
                scope
                    .project(&actual)
                    .unwrap()
                    .try_dispatch(&mut b, &mut Work::default())
                    .unwrap();
            }
            b.try_set_limit(b.charged()).unwrap();
            let access = scope.read_access().unwrap();
            let actual = access
                .reader
                .next_packet_into(access.packet, Instant::now() + Duration::from_secs(5));
            let mut pending = scope.project(&actual).unwrap();
            let before = super::super::tests::snapshot(pending.bank(), &b);
            let actual_ptr = pending.actual() as *const _;
            let observation = pending.bank().next_ordinal;
            for mode in [1, 2, 3, 4, 6, 5] {
                for _ in 0..2 {
                    let count = FreezeAudit::start();
                    let guard = super::fault::Guard::set(mode);
                    let result = catch_unwind(AssertUnwindSafe(|| {
                        if end {
                            pending.try_terminal(&mut b, &mut Work::default())
                        } else {
                            pending
                                .try_dispatch(&mut b, &mut Work::default())
                                .map(|_| ())
                        }
                    }));
                    drop(guard);
                    if mode == 5 {
                        assert!(result.is_err());
                    } else {
                        let result = result.unwrap();
                        assert!(
                            matches!(
                                result,
                                Err(DeliveryError::Phase(PhaseError::Admission(
                                    AdmissionError::InconsistentBuild
                                )))
                            ),
                            "end={end} mode={mode} result={result:?}"
                        );
                    }
                    let (_, writes, commits, bad) = count.finish();
                    assert_eq!((writes, commits, bad), (0, 0, false));
                    assert_eq!(super::super::tests::snapshot(pending.bank(), &b), before);
                    assert_eq!(
                        super::super::tests::inventory(pending.bank()) + scope_charge,
                        b.charged()
                    );
                    assert!(pending.events().is_none());
                    assert_eq!(pending.actual() as *const _, actual_ptr);
                    assert_eq!(pending.bank().next_ordinal, observation);
                    let charged = b.charged();
                    b.try_set_limit(charged + 1).unwrap();
                    b.try_set_limit(charged).unwrap();
                }
            }
            let count = FreezeAudit::start();
            if end {
                pending.try_terminal(&mut b, &mut Work::default())
            } else {
                pending
                    .try_dispatch(&mut b, &mut Work::default())
                    .map(|_| ())
            }
            .unwrap();
            audit(count.finish(), 2);
            ready_before_borrow(pending.bank(), &[0, 1]);
            let accepted = super::super::tests::snapshot(pending.bank(), &b);
            assert!(matches!(
                if end {
                    pending.try_terminal(&mut b, &mut Work::default())
                } else {
                    pending
                        .try_dispatch(&mut b, &mut Work::default())
                        .map(|_| ())
                },
                Err(DeliveryError::AlreadyAccepted)
            ));
            assert_eq!(super::super::tests::snapshot(pending.bank(), &b), accepted);
        }
    });
}

#[test]
fn freeze_foreign_stale_and_equal_empty_receivers_cannot_authorize_a_revision() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut a = Stream::new(
            [setup(7, 0, 0, b""), setup(7, 1, 0, b"X:y;")].concat(),
            true,
        );
        let mut z = Stream::new(setup(7, 0, 0, b""), true);
        let mut ba = ManagedBudget::new(16 << 20);
        let mut bz = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut ba);
        let mut q = root(c, 1, &mut bz);
        packet(&mut a, &mut p, &mut ba, 0);
        packet(&mut z, &mut q, &mut bz, 0);
        let o = get(&p.owners, 0).unwrap();
        let plan = strict::revision::FreezePlan::prepare(
            &o.mapped,
            FreezePermit {
                owner: 0,
                receiver: std::ptr::from_ref(&o.mapped).addr(),
            },
        )
        .unwrap();
        assert!(
            plan.validate(&get(&q.owners, 0).unwrap().mapped, 0)
                .is_err()
        );
        packet(&mut a, &mut p, &mut ba, 0);
        assert!(
            plan.validate(&get(&p.owners, 0).unwrap().mapped, 0)
                .is_err()
        );
        terminal(&mut a, &mut p, &mut ba, 1);
        terminal(&mut z, &mut q, &mut bz, 1);
        drop((a, z)); // zero retained core credits; original maps/info remain owned.
        let p = moved(p);
        assert!(
            !p.revision(0)
                .unwrap()
                .unwrap()
                .same_revision(&q.revision(0).unwrap().unwrap())
        );
        assert!(p.revision(1).is_err());
        assert!(
            plan.validate(&get(&p.owners, 0).unwrap().mapped, 0)
                .is_err()
        );
    });
    fn moved(p: Producer<'_>) -> Producer<'_> {
        p
    }
}

#[test]
fn freeze_actual_source_live_borrows_have_positive_and_targeted_compile_controls() {
    use std::{fs, path::Path, process::Command};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let dir = std::env::temp_dir().join(format!("tmats-revision-loan-{}", std::process::id()));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(dir.clone());
    fn copy(a: &Path, b: &Path) {
        fs::create_dir_all(b).unwrap();
        for e in fs::read_dir(a).unwrap() {
            let e = e.unwrap();
            let to = b.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy(&e.path(), &to)
            } else {
                fs::copy(e.path(), to).unwrap();
            }
        }
    }
    copy(&root, &dir);
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"),
        dir.join("Cargo.lock"),
    )
    .unwrap();
    // Build the REAL source with its normal dependencies; only a private probe
    // is appended. No alternative Revision, producer stub, or cfg(test) hook.
    fs::write(
        dir.join("Cargo.toml"),
        r#"[package]
name="tmats-revision-probe"
version="0.0.0"
edition="2024"
[workspace]
[lib]
path="lib.rs"
[features]
default=["std"]
std=["irig106-types/std"]
[dependencies]
irig106-core="=0.3.0"
irig106-types={version="=0.2.0",default-features=false}
"#,
    )
    .unwrap();
    fn compile(dir: &Path) -> std::process::Output {
        Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
            .args([
                "check",
                "--offline",
                "--lib",
                "--quiet",
                "-j1",
                "--manifest-path",
            ])
            .arg(dir.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(dir.join("target"))
            .output()
            .unwrap()
    }
    let module = dir.join("setup_sequence/mapped/phase/paged.rs");
    let original = fs::read_to_string(&module).unwrap();
    for (name, body, code) in [
        (
            "replay_pass",
            "let r=p.revision(0).unwrap().unwrap();let mut b=ManagedBudget::new(4096);let mut w=crate::replay::Workspace::admit::<revision::Revision<'_, '_>>(&mut b).unwrap();let _=r.replay_to(&mut std::io::sink(),&mut w,&mut crate::replay::Work::default());",
            None,
        ),
        (
            "replay_alias",
            "let r=p.revision(0).unwrap().unwrap();let mut b=ManagedBudget::new(4096);let mut w=crate::replay::Workspace::admit::<revision::Revision<'_, '_>>(&mut b).unwrap();let _=&mut *p;let _=r.replay_to(&mut std::io::sink(),&mut w,&mut crate::replay::Work::default());",
            Some("E0502"),
        ),
        (
            "replay_no_authority",
            "let r=p.revision(0).unwrap().unwrap();let mut b=ManagedBudget::new(4096);let mut w=crate::replay::Workspace::admit::<revision::Revision<'_, '_>>(&mut b).unwrap();let result=r.replay_to(&mut std::io::sink(),&mut w,&mut crate::replay::Work::default()).unwrap();let _=result.governing();",
            Some("E0599"),
        ),
        (
            "assessment_pass",
            "let a=p.assessment(0,None).unwrap();let _=(a.ordinal(),a.snapshot(),a.superseded_by());",
            None,
        ),
        (
            "assessment_alias",
            "let a=p.assessment(0,None).unwrap();let _=&mut *p;let _=a.ordinal();",
            Some("E0502"),
        ),
        (
            "assessment_move",
            "let a=p.assessment(0,None).unwrap();drop(p);let _=a.ordinal();",
            Some("E0505"),
        ),
        (
            "assessment_clone",
            "let a=p.assessment(0,None).unwrap();let _=a.clone();",
            Some("E0599"),
        ),
        (
            "assessment_constructor",
            "let r=p.revision(0).unwrap().unwrap();let o=get(&p.owners,0).unwrap();let _=assessment::Assessment{revision:r,owner:o,ordinal:0};",
            Some("E0451"),
        ),
        (
            "assessment_no_authority",
            "let a=p.assessment(0,None).unwrap();let _=a.complete();",
            Some("E0599"),
        ),
        (
            "pass",
            "let r=p.revision(0).unwrap().unwrap();let i=r.item(0);let _=(r.cursor(),r.pairs(),i);",
            None,
        ),
        (
            "alias",
            "let r=p.revision(0).unwrap().unwrap();let _=&mut *p;let _=r.text_len();",
            Some("E0502"),
        ),
        (
            "move",
            "let r=p.revision(0).unwrap().unwrap();drop(p);let _=r.text_len();",
            Some("E0505"),
        ),
        (
            "move_owned",
            "let r=p.revision(0).unwrap().unwrap();let moved=std::convert::identity(p);let _=(moved,r.text_len());",
            Some("E0505"),
        ),
        (
            "clone",
            "let r=p.revision(0).unwrap().unwrap();let _=r.clone();",
            Some("E0599"),
        ),
        (
            "constructor",
            "let o=get(&p.owners,0).unwrap();let _=revision::Revision{producer:p,owner:o,id:0};",
            Some("E0451"),
        ),
    ] {
        let parameter = if name == "move_owned" {
            "Producer<'_>"
        } else {
            "&mut Producer<'_>"
        };
        fs::write(
            &module,
            format!("{original}\nfn revision_compile_probe(p:{parameter}){{{body}}}\n"),
        )
        .unwrap();
        let out = compile(&dir);
        let err = String::from_utf8_lossy(&out.stderr);
        if let Some(code) = code {
            assert!(!out.status.success(), "{name} compiled");
            assert!(err.contains(code), "{name}: {err}");
        } else {
            assert!(out.status.success(), "positive control: {err}");
        }
    }
    fs::write(&module,format!("{original}\nfn revision_escape(p:Producer<'_>)->revision::Revision<'_, '_>{{p.revision(0).unwrap().unwrap()}}\n")).unwrap();
    let out = compile(&dir);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("E0515"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn freeze_low_level_plan_and_final_ready_independently_refuse_frozen_storage() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for frozen_first in [false, true] {
            let mut bytes = setup(7, 0, 1, b"A:b;");
            if frozen_first {
                bytes.extend(time(9, 0));
            }
            bytes.extend(setup(7, 1, 1, b"C:d;"));
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 2, &mut b);
            packet(&mut s, &mut p, &mut b, 0);
            // The ready-path seam uses a REAL descriptor from a different
            // frozen owner. No non-test setter or caller-supplied authority.
            let mut other = Stream::new(setup(8, 0, 0, b""), true);
            let mut ob = ManagedBudget::new(16 << 20);
            let mut q = root(c, 1, &mut ob);
            packet(&mut other, &mut q, &mut ob, 0);
            terminal(&mut other, &mut q, &mut ob, 1);
            let descriptor = *get(&q.owners, 0).unwrap().mapped.frozen().unwrap();
            if frozen_first {
                packet(&mut s, &mut p, &mut b, 1);
            }
            s.packet(|raw| {
                let packet = Packet::read(raw, c).unwrap();
                let before = super::super::tests::snapshot(&p, &b);
                let o = get_mut(&mut p.owners, 0).unwrap();
                let scope = joining_scope(&o.mapped, &packet);
                assert!(
                    o.mapped
                        .state()
                        .preview_fragment(packet.observation, scope)
                        .appends_text(),
                    "router alone cannot pin either low-level guard"
                );
                let mut w = PageWork::default();
                let plan = o.mapped.plan_core(
                    raw.source(),
                    packet.observation,
                    scope,
                    (b.limit(), b.charged()),
                    &mut w,
                );
                if frozen_first {
                    assert!(matches!(plan, Err(AdmissionError::InconsistentBuild)));
                } else {
                    let plan = plan.unwrap();
                    let r = b.reserve(plan.planned_peak()).unwrap();
                    let mut ready = plan.prepare(&r, 0, &mut w).unwrap();
                    ready.validate(&mut w).unwrap();
                    assert!(matches!(
                        ready.check_frozen_guard(descriptor, &mut w),
                        Err(AdmissionError::InconsistentBuild)
                    ));
                    ready.validate(&mut w).unwrap();
                }
                assert_eq!(super::super::tests::snapshot(&p, &b), before);
            });
        }
    });
}

#[test]
fn freeze_untrusted_marker_and_unknowns_preserve_bytes_until_a_real_boundary() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let bad = frame(9, 1, 0x11, &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0], true, false);
        let mut s = Stream::new(
            [
                time(9, 0),
                setup(7, 0, 1, b"A:b;"),
                bad,
                time(9, 2),
                setup(7, 1, 1, b"C:d;"),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b, 0);
        packet(&mut s, &mut p, &mut b, 0);
        s.packet(|raw| {
            assert!(!Packet::read(raw, c).unwrap().marker_supported());
            let counter = FreezeAudit::start();
            p.dispatch(raw, &mut b, &mut Work::default()).unwrap();
            audit(counter.finish(), 0);
        });
        ready_before_borrow(&p, &[]);
        packet(&mut s, &mut p, &mut b, 1);
        let descriptor = *get(&p.owners, 0).unwrap().mapped.frozen().unwrap();
        let pointer = get(&p.owners, 0)
            .unwrap()
            .mapped
            .pair(0)
            .unwrap()
            .fragment()
            .text_bytes()
            .as_ptr();
        for _ in 0..2 {
            let counter = FreezeAudit::start();
            p.observe_unavailable_unknown(
                super::super::tests::unknown(),
                &mut b,
                &mut Work::default(),
            )
            .unwrap();
            audit(counter.finish(), 0);
        }
        // This REAL receipt is Q's first same-channel follower and S's handoff.
        // The old revision stays the same even after its active slot is reused.
        packet(&mut s, &mut p, &mut b, 0);
        assert_eq!(p.owner_count(), 2);
        let r = p.revision(0).unwrap().unwrap();
        assert_eq!(
            r.cursor()
                .flat_map(|(_, b)| b.iter().copied())
                .collect::<Vec<_>>(),
            b"A:b;"
        );
        assert_eq!(
            r.pairs().next().unwrap().fragment().text_bytes().as_ptr(),
            pointer
        );
        assert_eq!(
            get(&p.owners, 0).unwrap().mapped.frozen(),
            Some(&descriptor)
        );
        assert!(
            get(&p.owners, 0)
                .unwrap()
                .phase
                .has(Role::FirstContinuousFollower)
        );
        assert_eq!(p.recipient.destination().unwrap().owner, 1);
        terminal(&mut s, &mut p, &mut b, 1);
        assert!(
            !p.revision(0)
                .unwrap()
                .unwrap()
                .same_revision(&p.revision(1).unwrap().unwrap())
        );
        assert_eq!(
            get(&p.owners, 0).unwrap().mapped.frozen(),
            Some(&descriptor)
        );
    });
}

#[test]
fn freeze_descriptor_staging_and_borrow_controls_have_native_and_i686_inventory_pins() {
    let got = (
        size_of::<strict::revision::Descriptor>(),
        size_of::<strict::revision::FreezePlan>(),
        size_of::<Revision<'_, '_>>(),
        size_of::<Item<'_, '_>>(),
        size_of::<Cursor<'_>>(),
        size_of::<Ranges<'_>>(),
        size_of::<Maps<'_>>(),
        size_of::<Staged>() - size_of::<Plan>(),
        size_of::<FreezePermit>(),
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(got, (288, 464, 24, 56, 24, 32, 96, 880, 16));
    #[cfg(target_pointer_width = "32")]
    assert_eq!(got, (148, 236, 12, 28, 12, 16, 48, 452, 8));
    println!(
        "R3c {}-bit descriptor/plan/revision/item/cursor/ranges/maps/staged-delta/permit {got:?}",
        usize::BITS
    );
}

#[test]
fn freeze_encoding_prefix_seams_preserve_raw_regions_maps_and_original_receipt_facts() {
    for prefix in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\xff\xfe\0\0",
        b"\0\0\xfe\xff",
    ] {
        let text = [prefix, b"A:b;c:"].concat();
        for split in 0..=prefix.len() {
            in_context(ExactSetupLayout::V24R1, |c| {
                let mut s = Stream::new(
                    [
                        setup(7, 0, 0, &text[..split]),
                        setup(7, 1, 0, &text[split..]),
                    ]
                    .concat(),
                    true,
                );
                let mut b = ManagedBudget::new(16 << 20);
                let mut p = root(c, 1, &mut b);
                packet(&mut s, &mut p, &mut b, 0);
                packet(&mut s, &mut p, &mut b, 0);
                terminal(&mut s, &mut p, &mut b, 1);
                let r = p.revision(0).unwrap().unwrap();
                assert_eq!(r.marker(), crate::encoding::leading_marker(&text));
                assert_eq!(
                    r.items().map(|i| i.region()).collect::<Vec<_>>(),
                    FramedRegions::new(&text).collect::<Vec<_>>()
                );
                for item in r.items() {
                    assert_revision_maps(&r, item.region().raw_span(), item.map_raw());
                }
                for lo in 0..=text.len() {
                    for hi in lo..=text.len() {
                        let span = Span::new(lo, hi - lo, text.len()).unwrap();
                        assert_revision_maps(&r, span, r.map_range(span).unwrap());
                    }
                }
                for n in 0..2 {
                    let receipt = r.receipt(n).unwrap();
                    assert_eq!(receipt.pair_ordinal, Some(n));
                    assert_eq!(
                        receipt.event.observation().origin.packet_ordinal,
                        Some(n as u64)
                    );
                    assert!(receipt.scope.is_some());
                    assert!(r.packet_info(n).is_some());
                    assert_eq!(
                        receipt.after - receipt.before,
                        r.pairs().nth(n).unwrap().fragment().text_bytes().len()
                    );
                }
                assert!(r.receipt(2).is_none());
                assert!(r.packet_info(2).is_none());
            });
        }
    }
}

#[test]
fn freeze_original_owner_survives_page_roots_slot_reuse_and_reader_destruction() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut wire = time(9, 0);
        for n in 0..257 {
            wire.extend(setup(7, 0, 1, b"A:b;"));
            wire.extend(time(9, (n + 1) as u8));
        }
        let mut s = Stream::new(wire, true);
        let mut b = ManagedBudget::new(256 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b, 0);
        let mut original = None;
        for id in 0..257 {
            packet(&mut s, &mut p, &mut b, 0);
            let key = p.active_coordinate(id).unwrap();
            assert_eq!(key.key.slot(), 0);
            assert_eq!(key.key.owner(), id);
            packet(&mut s, &mut p, &mut b, 1);
            assert!(!p.current_coordinate(key));
            assert_eq!(p.active_count(), 0);
            if id == 0 {
                original = Some((
                    *get(&p.owners, 0).unwrap().mapped.frozen().unwrap(),
                    get(&p.owners, 0)
                        .unwrap()
                        .mapped
                        .pair(0)
                        .unwrap()
                        .fragment()
                        .text_bytes()
                        .as_ptr(),
                ));
            }
            if [0, 16, 256].contains(&id) {
                let old = p.revision(0).unwrap().unwrap();
                let new = p.revision(id).unwrap().unwrap();
                assert_eq!(old.same_revision(&new), id == 0);
                assert_eq!(
                    old.pairs().next().unwrap().fragment().text_bytes().as_ptr(),
                    original.unwrap().1
                );
                assert_eq!(
                    get(&p.owners, 0).unwrap().mapped.frozen(),
                    Some(&original.unwrap().0)
                );
                assert_eq!(
                    query_controls(),
                    Some(
                        2 * size_of::<usize>()
                            + std::mem::size_of_val(&old.pairs())
                            + std::mem::size_of_val(&old.items())
                    )
                );
                assert_eq!(query_controls(), Some(10 * size_of::<usize>()));
            }
        }
        terminal(&mut s, &mut p, &mut b, 0);
        drop(s);
        let p = std::convert::identity(p);
        let r = p.revision(0).unwrap().unwrap();
        assert_eq!(r.owner(), 0);
        assert_eq!(
            r.cursor()
                .flat_map(|(_, b)| b.iter().copied())
                .collect::<Vec<_>>(),
            b"A:b;"
        );
        assert!(r.packet_info(0).is_some());
        assert_eq!(
            r.pairs().next().unwrap().fragment().text_bytes().as_ptr(),
            original.unwrap().1
        );
    });
}

#[test]
#[allow(clippy::drop_non_drop)] // Explicit Pending/scope abandonment, never EOF.
fn freeze_paused_scope_and_abandoned_pending_marker_publish_nothing() {
    use crate::producer_delivery::DeliveryScope;
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new([setup(7, 0, 0, b"A:b;"), time(9, 0)].concat(), true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        let mut scope = DeliveryScope::admit(
            &mut s.reader,
            &mut s.buf,
            &mut p,
            (Some(3), Some(9)),
            &mut b,
        )
        .unwrap();
        let access = scope.read_access().unwrap();
        let actual = access
            .reader
            .next_packet_into(access.packet, Instant::now() + Duration::from_secs(5));
        scope
            .project(&actual)
            .unwrap()
            .try_dispatch(&mut b, &mut Work::default())
            .unwrap();
        let before = super::super::tests::snapshot(scope.bank(), &b);
        let count = FreezeAudit::start();
        assert!(scope.bank().revision(0).unwrap().is_none()); // a pause is not EOF
        let access = scope.read_access().unwrap();
        let actual = access
            .reader
            .next_packet_into(access.packet, Instant::now() + Duration::from_secs(5));
        let pending = scope.project(&actual).unwrap();
        assert!(pending.events().is_none());
        drop(pending);
        assert!(matches!(
            scope.read_access(),
            Err(crate::producer_delivery::DeliveryError::UnfinishedDelivery)
        ));
        drop(scope);
        audit(count.finish(), 0);
        assert_eq!(super::super::tests::snapshot(&p, &b), before);
        assert_eq!(p.active_count(), 1);
        assert!(p.revision(0).unwrap().is_none());
    });
}
