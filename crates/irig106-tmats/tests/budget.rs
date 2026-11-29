//! Owner budget policy (2026-11-28): ledger oracles, not production inventory proof.

use irig106_tmats::{BudgetEditError, ManagedBudget};

fn state(budget: &ManagedBudget) -> (usize, usize) {
    (budget.limit(), budget.charged())
}

#[test]
fn default_is_512_mib_and_custom_limits_are_explicit() {
    let budget = ManagedBudget::default();
    assert_eq!(state(&budget), (536_870_912, 0));
    let mut zero = ManagedBudget::new(0);
    assert!(zero.try_add(0).is_ok());
    let error = zero.try_add(1).unwrap_err();
    assert_eq!(
        (error.limit(), error.charged(), error.requested()),
        (0, 0, 1)
    );
    assert!(!error.overflowed());
    assert_eq!(state(&zero), (0, 0));
}

#[test]
fn refusal_leaves_all_ledger_state_unchanged() {
    let mut budget = ManagedBudget::new(10);
    budget.try_add(6).unwrap();
    for _ in 0..3 {
        let before = state(&budget);
        let error = budget.try_add(5).unwrap_err();
        assert_eq!(
            (error.limit(), error.charged(), error.requested()),
            (10, 6, 5)
        );
        assert!(!error.overflowed());
        assert_eq!(state(&budget), before); // No accepted four-byte prefix.
    }
    budget.try_add(4).unwrap();
    assert_eq!(state(&budget), (10, 10)); // Exact fit is accepted.
    assert!(budget.try_add(0).is_ok());
    assert!(budget.try_add(1).is_err());
    assert_eq!(state(&budget), (10, 10));
}

#[test]
fn retry_after_relief_is_explicit_and_failure_is_not_terminal() {
    let mut budget = ManagedBudget::new(10);
    budget.try_add(8).unwrap();
    assert!(budget.try_add(3).is_err());
    assert_eq!(state(&budget), (10, 8));
    budget.try_release(2).unwrap();
    assert_eq!(state(&budget), (10, 6)); // Refused 3 was not buffered/retried.
    budget.try_add(3).unwrap();
    assert_eq!(state(&budget), (10, 9));
    budget.try_release(9).unwrap();
    budget.try_set_limit(2).unwrap();
    assert!(budget.try_add(3).is_err());
    assert_eq!(state(&budget), (2, 0));
    budget.try_set_limit(3).unwrap();
    assert_eq!(state(&budget), (3, 0)); // Changing the limit does not replay.
    budget.try_add(3).unwrap();
    assert_eq!(state(&budget), (3, 3));
}

#[test]
fn invalid_release_and_limit_changes_are_atomic() {
    let mut budget = ManagedBudget::new(10);
    budget.try_add(7).unwrap();
    assert_eq!(
        budget.try_release(8),
        Err(BudgetEditError::ReleaseExceedsCharge {
            charged: 7,
            requested: 8
        })
    );
    assert_eq!(state(&budget), (10, 7));
    assert_eq!(
        budget.try_set_limit(6),
        Err(BudgetEditError::LimitBelowCharge {
            charged: 7,
            requested_limit: 6
        })
    );
    assert_eq!(state(&budget), (10, 7));
    budget.try_set_limit(7).unwrap();
    assert_eq!(state(&budget), (7, 7));
    budget.try_release(0).unwrap();
    assert_eq!(state(&budget), (7, 7));
    budget.try_release(7).unwrap();
    assert_eq!(state(&budget), (7, 0));
}

#[test]
fn arithmetic_boundaries_never_wrap_or_allocate_by_limit() {
    let mut budget = ManagedBudget::new(usize::MAX);
    budget.try_add(usize::MAX).unwrap();
    let error = budget.try_add(1).unwrap_err();
    assert!(error.overflowed());
    assert_eq!(
        (error.limit(), error.charged(), error.requested()),
        (usize::MAX, usize::MAX, 1)
    );
    assert_eq!(state(&budget), (usize::MAX, usize::MAX));
    budget.try_release(usize::MAX).unwrap();
    assert_eq!(state(&budget), (usize::MAX, 0));
    assert!(budget.try_release(1).is_err());
    assert_eq!(state(&budget), (usize::MAX, 0));
    budget.try_add(1).unwrap();
    let error = budget.try_add(usize::MAX).unwrap_err();
    assert!(error.overflowed());
    assert_eq!(state(&budget), (usize::MAX, 1));
    budget.try_release(1).unwrap();
    budget.try_add(usize::MAX).unwrap();
    assert_eq!(state(&budget), (usize::MAX, usize::MAX));
}

#[test]
fn exhaustive_small_admission_oracle() {
    for limit in 0..=8 {
        for initial in 0..=limit {
            for requested in 0..=10 {
                let mut budget = ManagedBudget::new(limit);
                budget.try_add(initial).unwrap();
                // Small integers only; independent finite-capacity truth table.
                let expected = initial + requested;
                let result = budget.try_add(requested);
                assert_eq!(result.is_ok(), expected <= limit);
                assert_eq!(
                    state(&budget),
                    (limit, if expected <= limit { expected } else { initial })
                );
            }
        }
    }
}
