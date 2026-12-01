//! Test-only work visits in the REAL shared input/copy loops. No public hooks.
#[cfg(test)]
thread_local! {static INPUT:std::cell::Cell<usize>=const {std::cell::Cell::new(0)};}
#[inline]
pub(crate) fn input(_n: usize) {
    #[cfg(test)]
    INPUT.with(|c| c.set(c.get().checked_add(_n).expect("test work count fits usize")));
}
#[inline]
pub(crate) fn input_count() -> usize {
    #[cfg(test)]
    {
        INPUT.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        0
    }
}
