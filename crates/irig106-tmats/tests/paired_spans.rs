//! Metadata-only admission; synthetic host evidence, not a core/Q22 proof.
use irig106_tmats::{Format1Data, ManagedBudget, PairedDataSpans, SpanListAdmissionError};
use std::{cell::Cell, mem::size_of};

struct Evidence {
    channel: u16,
    integrity: &'static str,
}
struct SourceId(u64);
impl std::fmt::Debug for Evidence {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        panic!("must not format evidence")
    }
}
impl std::fmt::Debug for SourceId {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        panic!("must not format source identity")
    }
}

#[test]
fn capacity_charge_keeps_evidence_identity_and_raw_spans_paired() {
    let bytes = b"\x07\0\0\0SECRET";
    let spans: [&[u8]; 3] = [&bytes[..2], &[], &bytes[2..]];
    let evidence = Evidence {
        channel: 9,
        integrity: "Mismatch",
    };
    let source = SourceId(123);
    let mut budget = ManagedBudget::default();
    budget.try_add(7).unwrap();
    let list =
        PairedDataSpans::admit(|| spans.into_iter(), &evidence, &source, &mut budget).unwrap();
    let expected = size_of::<PairedDataSpans<'_, Evidence, SourceId>>()
        + list.span_capacity() * size_of::<&[u8]>();
    assert_eq!(list.metadata_bytes(), expected);
    assert_eq!(budget.charged(), 7 + expected);
    assert!(std::ptr::eq(list.evidence(), &evidence));
    assert!(std::ptr::eq(list.source_identity(), &source));
    assert_eq!(list.evidence().channel, 9);
    assert_eq!(list.evidence().integrity, "Mismatch");
    assert_eq!(list.source_identity().0, 123);
    assert_eq!(list.spans(), spans);
    for (got, original) in list.spans().iter().zip(spans) {
        assert_eq!(got.as_ptr(), original.as_ptr());
    }
    let view = list.format1_data().unwrap();
    assert_eq!(view.csdw_bytes(), [7, 0, 0, 0]);
    assert_eq!(
        view.text_spans().flatten().copied().collect::<Vec<_>>(),
        b"SECRET"
    );
    let debug = format!("{list:?}");
    assert_eq!(
        debug,
        format!(
            "PairedDataSpans {{ span_count: 3, span_capacity: {}, metadata_bytes: {}, .. }}",
            list.span_capacity(),
            expected
        )
    );
    let charge = list.metadata_bytes();
    drop(list);
    assert_eq!(budget.charged(), 7 + charge);
    budget.try_release(charge).unwrap();
    assert_eq!(budget.charged(), 7);
}

#[test]
fn preflight_refusal_is_atomic_and_explicit_retry_after_relief_succeeds() {
    let spans: [&[u8]; 2] = [b"1234", b"x;"];
    let planned = size_of::<PairedDataSpans<'_, (), ()>>() + 2 * size_of::<&[u8]>();
    let mut budget = ManagedBudget::new(planned);
    budget.try_add(1).unwrap();
    let calls = Cell::new(0);
    let factory = || {
        calls.set(calls.get() + 1);
        spans.into_iter()
    };
    let before = (budget.limit(), budget.charged());
    match PairedDataSpans::admit(factory, &(), &(), &mut budget).unwrap_err() {
        SpanListAdmissionError::BudgetExhausted(error) => {
            assert_eq!(error.limit(), planned);
            assert_eq!(error.charged(), 1);
            assert_eq!(error.requested(), planned);
        }
        other => panic!("unexpected refusal {other:?}"),
    }
    assert_eq!(calls.get(), 1); // Collection pass was never invoked.
    assert_eq!((budget.limit(), budget.charged()), before);
    budget.try_release(1).unwrap();
    assert_eq!(calls.get(), 1); // No buffered/automatic retry.
    let list = PairedDataSpans::admit(factory, &(), &(), &mut budget).unwrap();
    assert_eq!(calls.get(), 3);
    assert_eq!(budget.charged(), list.metadata_bytes());
    assert_eq!(list.spans(), spans);
}

#[test]
fn changed_iterator_counts_refuse_without_publishing_a_prefix() {
    let spans: [&[u8]; 2] = [b"1234", b"x;"];
    for (first, second) in [(1, 2), (2, 1)] {
        let calls = Cell::new(0);
        let factory = || {
            let count = if calls.get() == 0 { first } else { second };
            calls.set(calls.get() + 1);
            spans.into_iter().take(count)
        };
        let mut budget = ManagedBudget::default();
        budget.try_add(7).unwrap();
        let before = (budget.limit(), budget.charged());
        assert!(matches!(
            PairedDataSpans::admit(factory, &(), &(), &mut budget),
            Err(SpanListAdmissionError::SpanCountChanged)
        ));
        assert_eq!((budget.limit(), budget.charged()), before);
        assert_eq!(calls.get(), 2);
    }
}

#[test]
fn first_excess_span_refuses_before_pulling_any_further_item() {
    for count in [0, 1, 3] {
        let calls = Cell::new(0);
        let factory = || {
            let second_pass = calls.get() != 0;
            calls.set(calls.get() + 1);
            std::iter::repeat(&b"x"[..])
                .take(count + usize::from(second_pass))
                .chain(std::iter::from_fn(move || {
                    assert!(!second_pass, "pulled past first excess span");
                    None
                }))
        };
        let mut budget = ManagedBudget::default();
        budget.try_add(7).unwrap();
        let before = (budget.limit(), budget.charged());
        assert!(matches!(
            PairedDataSpans::admit(factory, &(), &(), &mut budget),
            Err(SpanListAdmissionError::SpanCountChanged)
        ));
        assert_eq!((budget.limit(), budget.charged()), before);
        assert_eq!(calls.get(), 2);
    }
}

#[test]
fn empty_span_lists_still_charge_inline_metadata() {
    let mut budget = ManagedBudget::default();
    let list = PairedDataSpans::admit(std::iter::empty, &(), &(), &mut budget).unwrap();
    assert!(list.spans().is_empty());
    assert_eq!(
        list.metadata_bytes(),
        size_of::<PairedDataSpans<'_, (), ()>>()
    );
    assert_eq!(budget.charged(), list.metadata_bytes());
    assert!(list.format1_data().is_err()); // Metadata admission is not Format-1 validation.
}

#[test]
fn debug_is_bounded_even_for_a_large_aliased_payload() {
    let bytes = vec![b'Z'; 512 * 1024];
    let spans = vec![bytes.as_slice(); 256];
    let view = Format1Data::new(&spans).unwrap();
    for debug in [format!("{view:?}"), format!("{view:#?}")] {
        assert!(debug.len() < 300, "Debug must not traverse payload");
        assert!(debug.contains("134217728"));
        assert!(!debug.contains("ZZZZ"));
    }
}
