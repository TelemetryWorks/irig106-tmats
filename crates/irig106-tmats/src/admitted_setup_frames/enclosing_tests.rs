use super::*;
use std::cell::Cell;

struct Enclosing<'s> {
    frames: AdmittedSetupFrames<'s>,
    extra_controls: [usize; 7],
}
impl Enclosing<'_> {
    // Independent inventory, not the generic charging function under test.
    fn inventory(&self) -> usize {
        size_of::<Self>() + self.frames.region_capacity() * size_of::<FramedRegion>()
    }
}
fn finish(frames: AdmittedSetupFrames<'_>) -> Enclosing<'_> {
    Enclosing {
        frames,
        extra_controls: [0; 7],
    }
}
fn planned(count: usize) -> usize {
    size_of::<Enclosing<'_>>() + count * size_of::<FramedRegion>()
}

#[test]
fn complete_enclosing_header_and_slots_are_charged_before_any_builder_or_finish() {
    let (sequence, mut budget) = tests::fixture(b"A:;B:;");
    let before = budget.charged();
    let called = Cell::new(false);
    for allowance in [
        size_of::<AdmittedSetupFrames<'_>>() + 2 * size_of::<FramedRegion>(),
        size_of::<Enclosing<'_>>(),
        planned(2) - 1,
    ] {
        budget.try_set_limit(before + allowance).unwrap();
        let err = admit_with_builder_into::<Enclosing<'_>>(
            &sequence,
            2,
            &mut budget,
            |_| panic!("build before full reservation"),
            |frames| {
                called.set(true);
                finish(frames)
            },
        )
        .err()
        .unwrap();
        assert!(
            matches!(err,SetupFramesAdmissionError::BudgetExhausted{phase:AdmissionPhase::Preflight,charged,requested:Some(n),..} if charged==before&&n==planned(2))
        );
        assert!(!called.get());
        assert_eq!(budget.charged(), before);
    }
    let before = budget.charged();
    assert!(matches!(
        admit_with_builder_into::<Enclosing<'_>>(
            &sequence,
            usize::MAX,
            &mut budget,
            |_| panic!("overflow built"),
            finish
        ),
        Err(SetupFramesAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::Preflight,
            overflowed: true,
            requested: None,
            ..
        })
    ));
    assert_eq!(budget.charged(), before);
}

#[test]
fn actual_region_capacity_and_enclosing_inventory_commit_once_only_after_validation() {
    let (sequence, mut budget) = tests::fixture(b"A:;B:;");
    let before = budget.charged();
    let called = Cell::new(false);
    budget.try_set_limit(before + planned(2)).unwrap();
    let result = admit_with_builder_into::<Enclosing<'_>>(
        &sequence,
        2,
        &mut budget,
        |n| build(&sequence, n, 8, sequence.text_source().framed_regions()),
        |frames| {
            called.set(true);
            finish(frames)
        },
    );
    assert!(matches!(
        result,
        Err(SetupFramesAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            ..
        })
    ));
    assert!(!called.get());
    assert_eq!(budget.charged(), before);
    budget.try_set_limit(1 << 20).unwrap();
    let owner = admit_with_builder_into(
        &sequence,
        2,
        &mut budget,
        |n| build(&sequence, n, 8, sequence.text_source().framed_regions()),
        finish,
    )
    .unwrap();
    assert!(owner.frames.region_capacity() >= 8);
    assert_eq!(budget.charged(), before + owner.inventory());
    assert_eq!(owner.extra_controls, [0; 7]);
    assert!(std::ptr::eq(owner.frames.sequence(), &sequence));
    let charge = owner.inventory();
    drop(owner);
    assert_eq!(budget.charged(), before + charge);
    budget.try_release(charge).unwrap();
    assert_eq!(budget.charged(), before);
}

struct TemporaryInputs {
    bytes: Vec<u8>,
    indices: Vec<usize>,
}
impl TemporaryInputs {
    fn build(spare: bool) -> Self {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(if spare { 8 } else { 1 }).unwrap();
        bytes.push(0);
        let mut indices = Vec::new();
        indices
            .try_reserve_exact(if spare { 4 } else { 1 })
            .unwrap();
        indices.push(0);
        Self { bytes, indices }
    }
    fn inventory(&self) -> usize {
        size_of::<Self>() + self.bytes.capacity() + self.indices.capacity() * size_of::<usize>()
    }
    fn planned() -> usize {
        size_of::<Self>() + 1 + size_of::<usize>()
    }
}
// Test-only staged metadata replacement, NOT a producer/record/source hand-off.
// The actual old frames stay charged until a successful infallible replacement.
fn staged_replace<'s>(
    sequence: &'s OwnedSetupSequence,
    old: &mut Option<AdmittedSetupFrames<'s>>,
    budget: &mut ManagedBudget,
    spare: bool,
    region_spare: bool,
    finished: &Cell<bool>,
) -> Result<(Enclosing<'s>, usize, usize), SetupFramesAdmissionError> {
    let retired = old.as_ref().unwrap().managed_bytes().unwrap();
    let reservation = budget
        .reserve(planned(2) + TemporaryInputs::planned())
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let (ready, temporary_actual) = {
        let temporary = TemporaryInputs::build(spare);
        let ready = prepare_with_builder_for::<Enclosing<'s>>(sequence, 2, &reservation, |n| {
            build(
                sequence,
                n,
                if region_spare { 8 } else { n },
                sequence.text_source().framed_regions(),
            )
        })?;
        let temporary_actual = temporary.inventory();
        ready.check_peak(&reservation, temporary_actual)?;
        drop(temporary);
        (ready, temporary_actual)
    };
    let owner = ready.commit_into(sequence, reservation, retired, |frames| {
        finished.set(true);
        finish(frames)
    })?;
    drop(old.take());
    Ok((owner, temporary_actual, retired))
}

#[test]
fn mandatory_success_ledger_keeps_retained_additions_not_dropped_temporary_peak() {
    let (sequence, mut budget) = tests::fixture(b"A:;B:;");
    let mut old = Some(sequence.admit_framed_source(&mut budget).unwrap());
    let before = budget.charged();
    let retired = old.as_ref().unwrap().managed_bytes().unwrap();
    let pointers = (
        sequence.pairs().as_ptr(),
        sequence.pairs()[0].fragment().text_bytes().as_ptr(),
    );
    let old_slots = (
        old.as_ref().unwrap().regions.as_ptr(),
        old.as_ref().unwrap().region_capacity(),
    );
    let finished = Cell::new(false);
    budget
        .try_set_limit(before + planned(2) + TemporaryInputs::planned())
        .unwrap();
    let err = staged_replace(&sequence, &mut old, &mut budget, true, false, &finished)
        .err()
        .unwrap();
    assert!(matches!(
        err,
        SetupFramesAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            ..
        }
    ));
    assert!(!finished.get());
    assert_eq!(budget.charged(), before);
    assert_eq!(
        (
            old.as_ref().unwrap().regions.as_ptr(),
            old.as_ref().unwrap().region_capacity()
        ),
        old_slots
    );
    assert_eq!(
        (
            sequence.pairs().as_ptr(),
            sequence.pairs()[0].fragment().text_bytes().as_ptr()
        ),
        pointers
    );
    budget.try_set_limit(1 << 20).unwrap();
    let (owner, temporary_actual, actual_retired) =
        staged_replace(&sequence, &mut old, &mut budget, true, false, &finished).unwrap();
    assert!(finished.get());
    assert!(old.is_none());
    assert_eq!(actual_retired, retired);
    assert!(temporary_actual > TemporaryInputs::planned());
    let retained_additions = owner.inventory();
    assert_eq!(budget.charged(), before - retired + retained_additions);
    assert_ne!(
        budget.charged(),
        before - retired + retained_additions + temporary_actual
    );
    assert_eq!(
        (
            sequence.pairs().as_ptr(),
            sequence.pairs()[0].fragment().text_bytes().as_ptr()
        ),
        pointers
    );
    drop(owner);
    assert_eq!(budget.charged(), before - retired + retained_additions);
    budget.try_release(retained_additions).unwrap();
    assert_eq!(budget.charged(), before - retired);
}

#[test]
fn private_finish_never_runs_on_build_validation_peak_or_retirement_refusal() {
    let (sequence, mut budget) = tests::fixture(b"A:;B:;");
    let before = budget.charged();
    let called = Cell::new(false);
    for bad in 0..3 {
        let result = admit_with_builder_into::<Enclosing<'_>>(
            &sequence,
            2,
            &mut budget,
            |n| match bad {
                0 => build(
                    &sequence,
                    n,
                    usize::MAX,
                    sequence.text_source().framed_regions(),
                ),
                1 => build(
                    &sequence,
                    n,
                    n,
                    sequence.text_source().framed_regions().take(1),
                ),
                _ => Err(SetupFramesAdmissionError::Scan(
                    SetupFramingError::InconsistentSource,
                )),
            },
            |frames| {
                called.set(true);
                finish(frames)
            },
        );
        assert!(result.is_err());
        assert!(!called.get());
        assert_eq!(budget.charged(), before);
    }
    let (foreign, _) = tests::fixture(b"A:;B:;");
    for failure in 0..3 {
        let reservation = budget.reserve(planned(2)).unwrap();
        let ready = prepare_with_builder_for::<Enclosing<'_>>(&sequence, 2, &reservation, |n| {
            build(&sequence, n, n, sequence.text_source().framed_regions())
        })
        .unwrap();
        if failure == 0 {
            assert!(matches!(
                ready.check_peak(&reservation, usize::MAX),
                Err(SetupFramesAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::ActualCapacity,
                    overflowed: true,
                    requested: None,
                    ..
                })
            ));
            drop(ready);
            drop(reservation);
        } else {
            let receiver = if failure == 1 { &foreign } else { &sequence };
            let retired = if failure == 2 { before + 1 } else { 0 };
            assert!(matches!(
                ready.commit_into(receiver, reservation, retired, |frames| {
                    called.set(true);
                    finish(frames)
                }),
                Err(SetupFramesAdmissionError::InconsistentBuild)
            ));
        }
        assert!(!called.get());
        assert_eq!(budget.charged(), before);
    }
}

#[test]
fn actual_spare_region_peak_is_checked_while_temporary_inputs_are_alive() {
    let (sequence, mut budget) = tests::fixture(b"A:;B:;");
    let mut old = Some(sequence.admit_framed_source(&mut budget).unwrap());
    let before = budget.charged();
    let finished = Cell::new(false);
    let old_slots = (
        old.as_ref().unwrap().regions.as_ptr(),
        old.as_ref().unwrap().region_capacity(),
    );
    // The retained eight-slot owner fits; its simultaneous temporary inputs do not.
    budget.try_set_limit(before + planned(8)).unwrap();
    assert!(matches!(
        staged_replace(&sequence, &mut old, &mut budget, false, true, &finished),
        Err(SetupFramesAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            ..
        })
    ));
    assert!(!finished.get());
    assert_eq!(budget.charged(), before);
    assert_eq!(
        (
            old.as_ref().unwrap().regions.as_ptr(),
            old.as_ref().unwrap().region_capacity()
        ),
        old_slots
    );
    budget.try_set_limit(1 << 20).unwrap();
    let (owner, temporary, retired) =
        staged_replace(&sequence, &mut old, &mut budget, false, true, &finished).unwrap();
    assert!(owner.frames.region_capacity() >= 8);
    assert!(temporary > 0);
    assert_eq!(budget.charged(), before - retired + owner.inventory());
    assert_ne!(
        budget.charged(),
        before - retired + owner.inventory() + temporary
    );
}

#[test]
fn inconsistent_framing_is_rejected_before_an_oversized_capacity_peak() {
    let (sequence, mut budget) = tests::fixture(b"A:;B:;");
    let (foreign, _) = tests::fixture(b"AA;B:;");
    let before = budget.charged();
    let called = Cell::new(false);
    let source_slots = sequence.pairs().as_ptr();
    budget.try_set_limit(before + planned(2)).unwrap();
    // Equal raw extents/count, different first-region colon syntax. The builder
    // labels the actual receiver but supplies foreign framing and spare slots.
    // Preparation must reject syntax before the eight-slot peak is considered.
    let error = admit_with_builder_into::<Enclosing<'_>>(
        &sequence,
        2,
        &mut budget,
        |n| build(&sequence, n, 8, foreign.text_source().framed_regions()),
        |frames| {
            called.set(true);
            finish(frames)
        },
    )
    .err()
    .unwrap();
    assert!(matches!(
        error,
        SetupFramesAdmissionError::InconsistentBuild
    ));
    assert!(!called.get());
    assert_eq!(budget.charged(), before);
    assert_eq!(sequence.pairs().as_ptr(), source_slots);
}

#[test]
fn equal_content_foreign_label_is_rejected_before_an_oversized_capacity_peak() {
    let (sequence, mut budget) = tests::fixture(b"A:;B:;");
    let (foreign, _) = tests::fixture(b"A:;B:;");
    assert!(!std::ptr::eq(&sequence, &foreign));
    let before = budget.charged();
    let called = Cell::new(false);
    let source_slots = sequence.pairs().as_ptr();
    budget.try_set_limit(before + planned(2)).unwrap();
    let error = admit_with_builder_into::<Enclosing<'_>>(
        &sequence,
        2,
        &mut budget,
        |n| build(&foreign, n, 8, foreign.text_source().framed_regions()),
        |frames| {
            called.set(true);
            finish(frames)
        },
    )
    .err()
    .unwrap();
    assert!(matches!(
        error,
        SetupFramesAdmissionError::InconsistentBuild
    ));
    assert!(!called.get());
    assert_eq!(budget.charged(), before);
    assert_eq!(sequence.pairs().as_ptr(), source_slots);
}
