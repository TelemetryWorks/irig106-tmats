//! Source/frame composition driver, NOT a producer or strict candidate. Its
//! standalone pair is returned (charged), then explicitly released by fixtures.
use super::*;
use crate::{SetupJoinFields, SetupPacketOrigin, framing::FramedRegions};
const L: usize = usize::BITS as usize / 4 + 1;
// Independent enclosing TEST-driver controls. Plan and post-finish Ready are
// prepaid; Prepared's full header is in each frame stage's planned/actual peak.
// No invented claim about the future producer's actual ready layout.
fn controls() -> usize {
    size_of::<Frames>() + size_of::<FramePlan<'_, '_, '_, '_>>() + size_of::<ReadyFrames<'_>>()
}
fn fixture() -> (Frames, ManagedBudget) {
    let frames = Frames::empty();
    let mut budget = ManagedBudget::new(1 << 28);
    budget.try_add(controls()).unwrap();
    (frames, budget)
}
fn obs(data: &Format1Data<'_>, ordinal: usize) -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(2),
            input: Some(3),
            packet_ordinal: Some(ordinal as u64),
            packet_offset: Some((ordinal * 64) as u64),
        },
        fields: SetupJoinFields {
            channel: Some(7),
            data_type: Some(1),
            sequence: Some(ordinal as u8),
            format: Some(false),
            rccver: Some(14),
        },
        raw_csdw: Some(data.csdw_bytes()),
        text_span: Span::new(4, data.text_len(), data.data_len()),
    }
}
fn input_pieces(data: &Format1Data<'_>) -> Vec<SetupSourcePiece> {
    let mut offset = 4;
    data.text_spans()
        .map(|text| {
            let piece = SetupSourcePiece {
                packet_span: Span::new(offset, text.len(), data.data_len()).unwrap(),
                block: None,
            };
            offset += text.len();
            piece
        })
        .collect()
}
fn inventory(frames: &Frames) -> usize {
    controls() + crate::paged_slots::tests::inventory(&frames.completed)
        - size_of::<PagedSlots<FramedRegion>>()
}

fn page_counts(mut n: usize) -> (usize, usize) {
    if n == 0 {
        return (0, 0);
    }
    n = (n - 1) / 16 + 1;
    let leaves = n;
    let mut branches = 0;
    while n > 1 {
        n = (n - 1) / 16 + 1;
        branches += n;
    }
    (leaves, branches)
}
fn independent_peak(old: usize, added: usize) -> usize {
    let (a, b) = page_counts(old);
    let (c, d) = page_counts(old + added);
    (c - a) * 16 * size_of::<FramedRegion>()
        + (d - b) * 16 * crate::paged_slots::tests::node_size::<FramedRegion>()
        + size_of::<PreparedFrames<'_, '_, '_, '_, '_>>()
}
fn copy_and_frame_measured(
    frames: &mut Frames,
    data: &Format1Data<'_>,
    observation: SetupPacketObservation,
    pieces: &[SetupSourcePiece],
    budget: &mut ManagedBudget,
    w: &mut Work,
) -> (ProvenancedSetupFragment, usize) {
    let old_frames = frames.frame_count();
    let incoming_frames = data.text_spans().flatten().filter(|b| **b == b';').count(); // Test oracle, before work window.
    let expected_peak = independent_peak(old_frames, incoming_frames); // Test oracle outside work.
    let before_input = crate::work_counter::input_count();
    let before_pages = w.steps;
    let inputs = [SetupProvenanceInput {
        observation,
        text_len: data.text_len(),
        pieces,
    }];
    let pair_plan = PreparedSetupFragment::new(data, &inputs).unwrap();
    let pair_peak = pair_plan.planned_heap_bytes().unwrap() + size_of::<ProvenancedSetupFragment>();
    let plan = frames
        .plan(
            Source { data, pieces },
            observation,
            (budget.limit(), budget.charged()),
            w,
        )
        .unwrap();
    assert_eq!(plan.planned_peak(), expected_peak);
    let planned = plan.planned_peak() + pair_peak;
    let reservation = budget.reserve(planned).unwrap();
    let pair = pair_plan.build(data).unwrap();
    let staged = plan.prepare(&pair, &reservation, w).unwrap();
    reservation
        .check_actual(staged.actual_peak().unwrap() + pair.managed_bytes().unwrap())
        .unwrap();
    let ready = staged.finish(w).unwrap();
    let retained = ready.retained_bytes() + pair.managed_bytes().unwrap();
    reservation.commit_replacing(retained, 0).unwrap();
    ready.apply(w);
    let work = w.steps - before_pages + crate::work_counter::input_count() - before_input;
    (pair, work)
}
fn copy_and_frame(
    frames: &mut Frames,
    data: &Format1Data<'_>,
    observation: SetupPacketObservation,
    pieces: &[SetupSourcePiece],
    budget: &mut ManagedBudget,
    w: &mut Work,
) -> ProvenancedSetupFragment {
    copy_and_frame_measured(frames, data, observation, pieces, budget, w).0
}

fn release_pair(pair: ProvenancedSetupFragment, budget: &mut ManagedBudget) {
    let charge = pair.managed_bytes().unwrap();
    drop(pair);
    budget.try_release(charge).unwrap();
}
fn assert_oracle(frames: &Frames, whole: &[u8]) {
    let mut w = Work::default();
    let actual: Vec<_> = (0..frames.frame_count())
        .map(|i| *frames.frame(i, &mut w).unwrap())
        .chain(frames.suffix())
        .collect();
    assert_eq!(actual, FramedRegions::new(whole).collect::<Vec<_>>());
    assert_eq!(frames.marker(), crate::encoding::leading_marker(whole));
    assert_eq!(frames.extent(), whole.len());
}
fn append_bytes(frames: &mut Frames, text: &[u8], budget: &mut ManagedBudget, w: &mut Work) {
    let mut raw = vec![14, 0, 0, 0];
    raw.extend_from_slice(text);
    let spans = [raw.as_slice()];
    let data = Format1Data::new(&spans).unwrap();
    let pieces = input_pieces(&data);
    let observation = obs(&data, frames.contributions());
    let pair = copy_and_frame(frames, &data, observation, &pieces, budget, w);
    assert_eq!(pair.fragment().text_bytes(), text);
    release_pair(pair, budget);
}

/// Interpretations: INT-035, INT-037
#[test]
fn real_continuation_and_pages_match_unchanged_oracle_for_all_short_partitions() {
    for len in 0usize..=5 {
        for mut code in 0..4usize.pow(len as u32) {
            let raw: Vec<_> = (0..len)
                .map(|_| {
                    let b = [b'a', b':', b';', 0xff][code % 4];
                    code /= 4;
                    b
                })
                .collect();
            for mask in 0..1usize << len.saturating_sub(1) {
                let (mut frames, mut budget) = fixture();
                let mut w = Work::default();
                let mut start = 0;
                for end in 1..=len {
                    if end == len || mask & (1 << (end - 1)) != 0 {
                        append_bytes(&mut frames, b"", &mut budget, &mut w);
                        append_bytes(&mut frames, &raw[start..end], &mut budget, &mut w);
                        assert_oracle(&frames, &raw[..end]);
                        start = end;
                    }
                }
                append_bytes(&mut frames, b"", &mut budget, &mut w);
                assert_oracle(&frames, &raw);
                assert_eq!(inventory(&frames), budget.charged());
            }
        }
    }
}
/// Interpretations: INT-035, INT-037
#[test]
fn literal_suffix_and_marker_cache_cross_text_and_csdw_seams_without_old_reads() {
    for text in [
        b"A:b:c;;BROKEN;Z:".as_slice(),
        b"\xef\xbb\xbfA:b;",
        b"\0\0\xfe\xffX:;",
        b"\xff\xfe\0\0",
        b" \xef\xbb\xbf",
    ] {
        for cut in 0..=text.len() {
            let (mut frames, mut budget) = fixture();
            let mut w = Work::default();
            for part in [&text[..cut], b"", &text[cut..]] {
                let mut raw = vec![14, 0, 0, 0];
                raw.extend_from_slice(part);
                for seam in 0..=raw.len() {
                    // A separate owner for each DATA seam, including CSDW seams.
                    let (mut trial, mut credit) = fixture();
                    let mut ww = Work::default();
                    let spans = [&raw[..seam], b"", &raw[seam..]];
                    let data = Format1Data::new(&spans).unwrap();
                    let pieces = input_pieces(&data);
                    let observation = obs(&data, 0);
                    let pair = copy_and_frame(
                        &mut trial,
                        &data,
                        observation,
                        &pieces,
                        &mut credit,
                        &mut ww,
                    );
                    release_pair(pair, &mut credit);
                    assert_oracle(&trial, part);
                }
                append_bytes(&mut frames, part, &mut budget, &mut w);
            }
            assert_oracle(&frames, text);
            assert_eq!(frames.contributions(), 3);
        }
    }
}

#[test]
fn sixty_five_thousand_tiny_appends_bound_each_actual_frame_transaction() {
    for pattern in [b"x".as_slice(), b":::x", b";", b"A:b;"] {
        let (mut frames, mut budget) = fixture();
        let mut w = Work::default();
        let mut whole = Vec::new();
        for i in 0..65_536 {
            let byte = pattern[i % pattern.len()];
            let raw = [14, 0, 0, 0, byte];
            let spans = [raw.as_slice()];
            let data = Format1Data::new(&spans).unwrap();
            let pieces = input_pieces(&data);
            let observation = obs(&data, i);
            let (pair, work) = copy_and_frame_measured(
                &mut frames,
                &data,
                observation,
                &pieces,
                &mut budget,
                &mut w,
            );
            assert!(
                work <= 128 * (1 + spans.len() + pieces.len() + 2 * L),
                "pattern {pattern:?} append {i} work {work}"
            );
            release_pair(pair, &mut budget);
            whole.push(byte);
            if i % 4096 == 0 {
                assert_oracle(&frames, &whole);
                assert_eq!(frames.heap_bytes() + controls(), inventory(&frames));
                assert_eq!(budget.charged(), inventory(&frames));
            }
        }
        assert_oracle(&frames, &whole);
        assert_eq!(frames.contributions(), 65_536);
        let identity = frames.completed.identity();
        let cache = frames.cache;
        for _ in 0..1024 {
            // Empty TEXT still contributes, allocating no frame backing.
            let before = budget.charged();
            append_bytes(&mut frames, b"", &mut budget, &mut w);
            assert_eq!(frames.completed.identity(), identity);
            assert_eq!(frames.cache, cache);
            assert_eq!(budget.charged(), before);
        }
        assert_eq!(budget.charged(), inventory(&frames));
    }
}

#[test]
fn one_incoming_source_builds_many_frames_across_several_root_levels() {
    let (mut frames, mut budget) = fixture();
    let mut w = Work::default();
    append_bytes(&mut frames, b"OLD:x;A:b", &mut budget, &mut w);
    let old_pointer = std::ptr::from_ref(frames.frame(0, &mut Work::default()).unwrap());
    let text = b":c;BROKEN:v;".repeat(65_537);
    let mut raw = vec![14, 0, 0, 0];
    raw.extend_from_slice(&text);
    let spans = [&raw[..2], &raw[2..17], &raw[17..]];
    let data = Format1Data::new(&spans).unwrap();
    let pieces = input_pieces(&data);
    let observation = obs(&data, 1);
    let (pair, measured) = copy_and_frame_measured(
        &mut frames,
        &data,
        observation,
        &pieces,
        &mut budget,
        &mut w,
    );
    let t = text.iter().filter(|b| **b == b';').count();
    assert!(measured <= 128 * (text.len() + spans.len() + pieces.len() + (t + 1) * L));
    release_pair(pair, &mut budget);
    let mut whole = b"OLD:x;A:b".to_vec();
    whole.extend_from_slice(&text);
    assert_oracle(&frames, &whole);
    assert_eq!(frames.frame_count(), 131_075);
    assert_eq!(
        std::ptr::from_ref(frames.frame(0, &mut Work::default()).unwrap()),
        old_pointer
    );
    assert_eq!(inventory(&frames), budget.charged());
    let charged = budget.charged();
    drop(frames);
    assert_eq!(budget.charged(), charged);
    budget.try_release(charged).unwrap();
    assert_eq!(budget.charged(), 0);
}

#[test]
fn real_reader_new_sources_and_many_frame_packet_use_the_same_paged_stage() {
    use super::super::core_tests::{frame, observation, reader};
    use irig106_core::{BLOCK_BYTES, WholeEvent};
    use std::time::{Duration, Instant};
    for many in [false, true] {
        let payload = if many {
            b"A:b;".repeat(65_537)
        } else {
            Vec::new()
        };
        let bytes = if many {
            [
                frame(0, 1, b"OLD:x;BROKEN", false),
                frame(1, 1, &payload, true),
            ]
            .concat()
        } else {
            (0..65_536)
                .flat_map(|i| frame(i as u8, 1, &[b":::;"[i % 4]], false))
                .collect()
        };
        let (mut reader, mut buffer, pool) = reader(bytes);
        let (mut frames, mut budget) = fixture();
        let mut w = Work::default();
        let mut whole = Vec::new();
        let mut ordinal = 0;
        loop {
            let outcome = reader
                .next_packet_into(&mut buffer, Instant::now() + Duration::from_secs(5))
                .unwrap();
            let Some(WholeEvent::Packet) = outcome else {
                assert!(outcome.is_none());
                break;
            };
            let packet = CorePacketSource::new(&buffer).unwrap();
            let spans = packet.admit_data_spans(&mut budget).unwrap(); // Caller input ownership, separately admitted.
            let input_charge = spans.metadata_bytes();
            let data = spans.format1_data().unwrap();
            let mut offset = packet.info().ranges.data.start as usize + 4;
            let pieces: Vec<_> = data
                .text_spans()
                .map(|text| {
                    let p = SetupSourcePiece {
                        packet_span: Span::new(
                            offset,
                            text.len(),
                            packet.packet_facts().packet_length() as usize,
                        )
                        .unwrap(),
                        block: None,
                    };
                    offset += text.len();
                    p
                })
                .collect();
            let pieces_charge = size_of::<Vec<SetupSourcePiece>>()
                + pieces.capacity() * size_of::<SetupSourcePiece>();
            budget.try_add(pieces_charge).unwrap();
            let mut obs = observation(packet);
            obs.origin.packet_ordinal = Some(ordinal as u64);
            CorePayload::preflight(Some(packet), obs, true).unwrap();
            CorePayload::check_text(
                Some(packet),
                Source {
                    data: &data,
                    pieces: &pieces,
                },
                obs,
            )
            .unwrap();
            let t = data.text_spans().flatten().filter(|b| **b == b';').count(); // Oracle outside work.
            let source_spans = packet.data_spans().count(); // Oracle outside component window.
            let (pair, measured) =
                copy_and_frame_measured(&mut frames, &data, obs, &pieces, &mut budget, &mut w);
            assert!(
                measured <= 128 * (data.text_len() + source_spans + pieces.len() + (t + 1) * L)
            );
            // Returned standalone copy is the SAME shared copy/map builder. It
            // survives input disposal; the future strict candidate will retain
            // it in pages instead of this driver explicitly releasing it.
            assert_eq!(pair.provenance().fragments()[0].observation(), obs);
            for (actual, original) in pair.provenance().pieces().iter().zip(&pieces) {
                assert_eq!(actual.source(), *original);
            }
            whole.extend_from_slice(pair.fragment().text_bytes());
            drop(pieces);
            drop(spans);
            budget.try_release(input_charge + pieces_charge).unwrap();
            assert!(!pair.fragment().text_bytes().is_empty() || ordinal > 0);
            release_pair(pair, &mut budget);
            ordinal += 1;
            if ordinal % 4096 == 0 {
                assert_oracle(&frames, &whole);
            }
        }
        drop(buffer);
        drop(reader);
        drop(pool);
        assert_oracle(&frames, &whole);
        assert_eq!(frames.contributions(), if many { 2 } else { 65_536 });
        if many {
            assert_eq!(frames.frame_count(), 65_538);
            assert!(whole.len() > BLOCK_BYTES / 4);
        }
        assert_eq!(inventory(&frames), budget.charged());
    }
}

#[test]
fn full_frame_peak_precedes_copy_and_capacity_refusal_leaves_cache_and_pages_exact() {
    for old in [0usize, 15, 16, 255, 256] {
        let (mut frames, mut budget) = fixture();
        let mut w = Work::default();
        append_bytes(&mut frames, &b";".repeat(old), &mut budget, &mut w);
        let snapshot = (
            frames.completed.identity(),
            frames.cache,
            frames.generation,
            budget.charged(),
        );
        let spans = [b"\x0e\0\0\0A:b;".as_slice()];
        let data = Format1Data::new(&spans).unwrap();
        let pieces = input_pieces(&data);
        let observation = obs(&data, old);
        let inputs = [SetupProvenanceInput {
            observation,
            text_len: data.text_len(),
            pieces: &pieces,
        }];
        let pair_plan = PreparedSetupFragment::new(&data, &inputs).unwrap();
        let pair_peak =
            pair_plan.planned_heap_bytes().unwrap() + size_of::<ProvenancedSetupFragment>();
        let expected = independent_peak(old, 1) + pair_peak;
        budget
            .try_set_limit(budget.charged() + expected - 1)
            .unwrap();
        {
            let plan = frames
                .plan(
                    Source {
                        data: &data,
                        pieces: &pieces,
                    },
                    observation,
                    (budget.limit(), budget.charged()),
                    &mut w,
                )
                .unwrap();
            assert_eq!(plan.planned_peak() + pair_peak, expected);
            let result: Result<(), crate::BudgetExhausted> = (|| {
                let reservation = budget.reserve(expected)?;
                let fail_copy = || -> ProvenancedSetupFragment {
                    panic!("pair factory ran before full peak credit")
                };
                let pair = fail_copy();
                let _ready = plan.prepare(&pair, &reservation, &mut w);
                Ok(())
            })();
            assert!(matches!(result, Err(crate::BudgetExhausted { .. })));
        }
        assert_eq!(
            (
                frames.completed.identity(),
                frames.cache,
                frames.generation,
                budget.charged()
            ),
            snapshot
        );
        budget.try_set_limit(1 << 28).unwrap();
        let pair = copy_and_frame(
            &mut frames,
            &data,
            observation,
            &pieces,
            &mut budget,
            &mut w,
        );
        release_pair(pair, &mut budget);
        assert_eq!(inventory(&frames), budget.charged());
    }
}

#[test]
fn private_new_frame_shape_and_last_frame_error_or_unwind_preserve_old_state() {
    let (mut frames, mut budget) = fixture();
    let mut w = Work::default();
    append_bytes(&mut frames, b"OLD:x;A:b", &mut budget, &mut w);
    let snapshot = (
        frames.completed.identity(),
        frames.cache,
        frames.generation,
        budget.charged(),
    );
    let spans = [b"\x0e\0\0\0:c;Z:;Q:;".as_slice()];
    let data = Format1Data::new(&spans).unwrap();
    let pieces = input_pieces(&data);
    let observation = obs(&data, 1);
    let input = [SetupProvenanceInput {
        observation,
        text_len: data.text_len(),
        pieces: &pieces,
    }];
    // Fault fixture, not an admitted standalone owner. The stage receives a
    // shared borrow and cannot consume, alter or drop this caller-held pair.
    let pair = PreparedSetupFragment::new(&data, &input)
        .unwrap()
        .build(&data)
        .unwrap();
    let pointer = pair.fragment().text_bytes().as_ptr();
    for failure in 0..3 {
        {
            let plan = frames
                .plan(
                    Source {
                        data: &data,
                        pieces: &pieces,
                    },
                    observation,
                    (budget.limit(), budget.charged()),
                    &mut w,
                )
                .unwrap();
            let reservation = budget
                .reserve(plan.planned_peak() + pair.managed_bytes().unwrap())
                .unwrap();
            let mut calls = 0;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                plan.prepare_with(&pair, &reservation, &mut w, |frame| {
                    calls += 1;
                    if calls == 3 {
                        match failure {
                            0 => return Err(AdmissionError::InconsistentBuild),
                            1 => panic!("last new frame aborted before publication"),
                            _ => {
                                return Ok(
                                    FramedRegion::scanned(frame.raw_span(), Some(0), true).unwrap()
                                );
                            }
                        }
                    }
                    Ok(frame)
                })
            }));
            match result {
                Err(_) => assert_eq!(failure, 1),
                Ok(result) => assert!(matches!(result, Err(AdmissionError::InconsistentBuild))),
            }
            assert_eq!(calls, 3);
        }
        assert_eq!(
            (
                frames.completed.identity(),
                frames.cache,
                frames.generation,
                budget.charged()
            ),
            snapshot
        );
        assert_eq!(pair.fragment().text_bytes().as_ptr(), pointer);
        assert_oracle(&frames, b"OLD:x;A:b");
    }
    let fresh = copy_and_frame(
        &mut frames,
        &data,
        observation,
        &pieces,
        &mut budget,
        &mut w,
    );
    release_pair(fresh, &mut budget);
    assert_oracle(&frames, b"OLD:x;A:b:c;Z:;Q:;");
    assert_eq!(budget.charged(), inventory(&frames));
}

#[test]
fn incoming_source_and_cache_receiver_associations_are_checked_at_prepare_and_finish() {
    let (mut frames, mut budget) = fixture();
    let mut w = Work::default();
    append_bytes(&mut frames, b"A:b", &mut budget, &mut w);
    let snapshot = (
        frames.completed.identity(),
        frames.cache,
        frames.generation,
        budget.charged(),
    );
    let spans = [b"\x0e\0\0\0:c;".as_slice()];
    let data = Format1Data::new(&spans).unwrap();
    let pieces = input_pieces(&data);
    let observation = obs(&data, 1);
    let input = [SetupProvenanceInput {
        observation,
        text_len: data.text_len(),
        pieces: &pieces,
    }];
    let pair = PreparedSetupFragment::new(&data, &input)
        .unwrap()
        .build(&data)
        .unwrap();
    for failure in 0..5 {
        {
            let mut plan = frames
                .plan(
                    Source {
                        data: &data,
                        pieces: &pieces,
                    },
                    observation,
                    (budget.limit(), budget.charged()),
                    &mut w,
                )
                .unwrap();
            let reservation = budget
                .reserve(plan.planned_peak() + pair.managed_bytes().unwrap())
                .unwrap();
            if failure == 0 {
                plan.before.prefix[0] ^= 1;
                assert!(matches!(
                    plan.prepare(&pair, &reservation, &mut w),
                    Err(AdmissionError::InconsistentBuild)
                ));
            } else {
                let mut staged = plan.prepare(&pair, &reservation, &mut w).unwrap();
                if failure == 4 {
                    let mut foreign = Frames::empty();
                    staged.receiver = &mut foreign;
                    assert!(matches!(
                        staged.finish(&mut w),
                        Err(AdmissionError::InconsistentBuild)
                    ));
                } else {
                    match failure {
                        1 => staged.before.prefix[0] ^= 1,
                        2 => staged.generation += 1,
                        3 => staged.observation.origin.packet_offset = Some(999),
                        _ => unreachable!(),
                    }
                    assert!(matches!(
                        staged.finish(&mut w),
                        Err(AdmissionError::InconsistentBuild)
                    ));
                }
            }
        }
        assert_eq!(
            (
                frames.completed.identity(),
                frames.cache,
                frames.generation,
                budget.charged()
            ),
            snapshot
        );
    }
    // Same framing syntax does NOT excuse different actual bytes or a foreign map.
    let other_spans = [b"\x0e\0\0\0:x;".as_slice()];
    let other_data = Format1Data::new(&other_spans).unwrap();
    for foreign_map in [false, true] {
        let mut altered_obs = observation;
        if foreign_map {
            altered_obs.origin.packet_offset = Some(99);
        }
        let altered_data = if foreign_map { &data } else { &other_data };
        let altered_input = [SetupProvenanceInput {
            observation: altered_obs,
            text_len: altered_data.text_len(),
            pieces: &pieces,
        }];
        let wrong = PreparedSetupFragment::new(altered_data, &altered_input)
            .unwrap()
            .build(altered_data)
            .unwrap();
        {
            let plan = frames
                .plan(
                    Source {
                        data: &data,
                        pieces: &pieces,
                    },
                    observation,
                    (budget.limit(), budget.charged()),
                    &mut w,
                )
                .unwrap();
            let reservation = budget
                .reserve(plan.planned_peak() + wrong.managed_bytes().unwrap())
                .unwrap();
            assert!(matches!(
                plan.prepare(&wrong, &reservation, &mut w),
                Err(AdmissionError::InconsistentBuild)
            ));
        }
        assert_eq!(
            (
                frames.completed.identity(),
                frames.cache,
                frames.generation,
                budget.charged()
            ),
            snapshot
        );
    }
}

#[test]
fn control_inventory_and_checked_preflight_refusals_are_explicit() {
    let layout = (
        size_of::<Frames>(),
        size_of::<FramePlan<'_, '_, '_, '_>>(),
        size_of::<PreparedFrames<'_, '_, '_, '_, '_>>(),
        size_of::<ReadyFrames<'_>>(),
    );
    println!(
        "incoming frame controls {}-bit: owner={}, plan={}, prepared={}, ready={}",
        usize::BITS,
        layout.0,
        layout.1,
        layout.2,
        layout.3
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(layout, (320, 704, 10440, 10040));
    #[cfg(target_pointer_width = "32")]
    assert_eq!(layout, (164, 384, 3108, 2880));
    assert!(layout.2 >= layout.3);
    let (mut frames, mut budget) = fixture();
    let mut w = Work::default();
    for n in 0..4 {
        let raw = [0; 4];
        let spans = [&raw[..n]];
        assert_eq!(
            Format1Data::new(&spans).unwrap_err(),
            crate::Format1DataError::ShortData { len: n }
        );
        assert_eq!(frames.extent(), 0);
        assert_eq!(budget.charged(), controls());
    }
    let spans = [b"\x0e\0\0\0".as_slice()];
    let data = Format1Data::new(&spans).unwrap();
    let observation = obs(&data, 0);
    frames.generation = usize::MAX;
    assert!(matches!(
        frames.plan(
            Source {
                data: &data,
                pieces: &[]
            },
            observation,
            (budget.limit(), budget.charged()),
            &mut w
        ),
        Err(AdmissionError::BudgetExhausted {
            phase: AdmissionPhase::Preflight,
            overflowed: true,
            ..
        })
    ));
    frames.generation = 0;
    frames.cache.frames = 1;
    assert!(matches!(
        frames.plan(
            Source {
                data: &data,
                pieces: &[]
            },
            observation,
            (budget.limit(), budget.charged()),
            &mut w
        ),
        Err(AdmissionError::InconsistentBuild)
    ));
    frames.cache.frames = 0;
    let before = budget.charged();
    drop(frames);
    assert_eq!(budget.charged(), before);
    budget.try_release(before).unwrap();
}

#[test]
fn real_reader_flat_wrapper_matches_pre_refactor_scan_and_continuation_after_each_copy() {
    use super::super::core_tests::{frame, observation, reader};
    use irig106_core::WholeEvent;
    use std::time::{Duration, Instant};
    // Verbatim byte-loop semantics of the pre-refactor A2 scan, on the actual
    // immutable owned flat source. This comparator never calls the new kernel.
    fn old_scan(source: crate::SetupTextSource<'_>) -> Vec<FramedRegion> {
        let mut start = 0;
        let mut end = 0;
        let mut colon = None;
        let mut frames = Vec::new();
        for (offset, byte) in source.located_bytes() {
            assert_eq!(end, offset);
            end += 1;
            assert!(end <= source.text_len());
            if *byte == b';' {
                frames.push(
                    FramedRegion::scanned(
                        Span::new(start, end - start, source.text_len()).unwrap(),
                        colon,
                        true,
                    )
                    .unwrap(),
                );
                start = end;
                colon = None;
            } else if *byte == b':' && colon.is_none() {
                colon = Some(offset - start);
            }
        }
        assert_eq!(end, source.text_len());
        if end > start {
            frames.push(
                FramedRegion::scanned(
                    Span::new(start, end - start, source.text_len()).unwrap(),
                    None,
                    false,
                )
                .unwrap(),
            );
        }
        frames
    }
    for seed in 0..96 {
        let pieces: [&[u8]; 6] = [b"A:b", b":c;", b"", b"BROKEN", b":v;", b";\xff:;Z:"];
        let count = 1 + seed % 6;
        let bytes = (0..count)
            .flat_map(|i| frame(i as u8, 1, pieces[(i + seed / 6) % 6], seed % 2 == 1))
            .collect();
        let (mut reader, mut buffer, pool) = reader(bytes);
        let (mut frames, mut budget) = fixture();
        let mut w = Work::default();
        let mut flat = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
        let mut whole = Vec::new();
        for ordinal in 0..count {
            assert!(matches!(
                reader
                    .next_packet_into(&mut buffer, Instant::now() + Duration::from_secs(5))
                    .unwrap(),
                Some(WholeEvent::Packet)
            ));
            let packet = CorePacketSource::new(&buffer).unwrap();
            let spans = packet.admit_data_spans(&mut budget).unwrap();
            let input_charge = spans.metadata_bytes();
            let data = spans.format1_data().unwrap();
            let mut offset = packet.info().ranges.data.start as usize + 4;
            let map: Vec<_> = data
                .text_spans()
                .map(|s| {
                    let p = SetupSourcePiece {
                        packet_span: Span::new(
                            offset,
                            s.len(),
                            packet.packet_facts().packet_length() as usize,
                        )
                        .unwrap(),
                        block: None,
                    };
                    offset += s.len();
                    p
                })
                .collect();
            let mut obs = observation(packet);
            obs.origin.packet_ordinal = Some(ordinal as u64);
            CorePayload::check_text(
                Some(packet),
                Source {
                    data: &data,
                    pieces: &map,
                },
                obs,
            )
            .unwrap();
            let pair = copy_and_frame(&mut frames, &data, obs, &map, &mut budget, &mut w);
            whole.extend_from_slice(pair.fragment().text_bytes());
            // Comparator only: public flat adoption is OUTSIDE the frame-stage
            // operation and its counters. There is no production flat mirror.
            let mut incoming = Some(pair);
            flat.try_adopt(&mut incoming, &mut budget).unwrap();
            assert!(incoming.is_none());
            drop(spans);
            budget.try_release(input_charge).unwrap();
            let source = flat.text_source();
            let expected = old_scan(source);
            assert_eq!(
                source
                    .framed_regions()
                    .map(Result::unwrap)
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(FramedRegions::new(&whole).collect::<Vec<_>>(), expected);
            assert_oracle(&frames, &whole);
            assert_eq!(
                budget.charged(),
                inventory(&frames) + flat.managed_bytes().unwrap()
            );
        }
        drop(buffer);
        drop(reader);
        drop(pool);
        assert_oracle(&frames, &whole);
        assert_eq!(
            flat.text_source()
                .located_bytes()
                .map(|(_, byte)| *byte)
                .collect::<Vec<_>>(),
            whole
        );
    }
}

#[test]
fn combined_actual_peak_can_refuse_even_when_retained_output_would_fit() {
    let (mut frames, mut budget) = fixture();
    let mut w = Work::default();
    append_bytes(&mut frames, b"OLD:;", &mut budget, &mut w);
    let snapshot = (
        frames.completed.identity(),
        frames.cache,
        frames.generation,
        budget.charged(),
    );
    let spans = [b"\x01\x02\x03\x04A:;".as_slice()];
    let data = Format1Data::new(&spans).unwrap();
    let pieces = input_pieces(&data);
    let observation = obs(&data, 1);
    let input = [SetupProvenanceInput {
        observation,
        text_len: data.text_len(),
        pieces: &pieces,
    }];
    let pair_plan = PreparedSetupFragment::new(&data, &input).unwrap();
    let pair_peak = pair_plan.planned_heap_bytes().unwrap() + size_of::<ProvenancedSetupFragment>();
    // Private oversized allocation fixture: exact source bytes and map, but
    // actual text capacity exceeds its counted minimum. No public hook.
    let mut text = Vec::new();
    text.try_reserve_exact(1024).unwrap();
    text.extend_from_slice(b"A:;");
    let mut fixture_budget = ManagedBudget::default();
    let map = crate::SetupProvenance::admit(&input, &mut fixture_budget).unwrap();
    let pair = ProvenancedSetupFragment::from_test_parts(
        crate::OwnedSetupFragment::from_test_text(text),
        map,
    );
    let peak = independent_peak(frames.frame_count(), 1) + pair_peak;
    budget.try_set_limit(budget.charged() + peak).unwrap();
    {
        let plan = frames
            .plan(
                Source {
                    data: &data,
                    pieces: &pieces,
                },
                observation,
                (budget.limit(), budget.charged()),
                &mut w,
            )
            .unwrap();
        let reservation = budget.reserve(peak).unwrap();
        let staged = plan.prepare(&pair, &reservation, &mut w).unwrap();
        assert!(
            reservation
                .check_actual(staged.pages.retained_bytes() + pair.managed_bytes().unwrap())
                .is_ok()
        );
        assert!(
            reservation
                .check_actual(staged.actual_peak().unwrap() + pair.managed_bytes().unwrap())
                .is_err()
        );
    }
    assert_eq!(
        (
            frames.completed.identity(),
            frames.cache,
            frames.generation,
            budget.charged()
        ),
        snapshot
    );
    budget.try_set_limit(1 << 28).unwrap();
    let pair = copy_and_frame(
        &mut frames,
        &data,
        observation,
        &pieces,
        &mut budget,
        &mut w,
    );
    release_pair(pair, &mut budget);
    assert_oracle(&frames, b"OLD:;A:;");
    assert_eq!(budget.charged(), inventory(&frames));
}

#[test]
fn source_descriptor_term_includes_empty_and_csdw_only_spans() {
    let (mut frames, mut budget) = fixture();
    let mut w = Work::default();
    let mut spans: Vec<&[u8]> = vec![b""; 8192];
    spans.extend_from_slice(&[b"\x0e", b"\0", b"\0", b"\0", b"A:", b"b;"]);
    let data = Format1Data::new(&spans).unwrap();
    let pieces = input_pieces(&data);
    let observation = obs(&data, 0);
    let (pair, work) = copy_and_frame_measured(
        &mut frames,
        &data,
        observation,
        &pieces,
        &mut budget,
        &mut w,
    );
    assert!(work <= 128 * (data.text_len() + spans.len() + pieces.len() + 2 * L));
    assert!(work > spans.len()); // Real descriptor visits, not a byte-only proxy.
    release_pair(pair, &mut budget);
    assert_oracle(&frames, b"A:b;");
    assert_eq!(budget.charged(), inventory(&frames));
}
