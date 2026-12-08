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
        raw_count()
            .checked_add(page_count())
            .expect("combined test work fits")
    }
    #[cfg(not(test))]
    {
        0
    }
}

#[cfg(test)]
thread_local! {static PAGES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
#[inline]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn pages(_n: usize) {
    #[cfg(test)]
    PAGES.with(|c| c.set(c.get().checked_add(_n).expect("test page count fits")));
}
#[inline]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn raw_count() -> usize {
    #[cfg(test)]
    {
        INPUT.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        0
    }
}
#[inline]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn page_count() -> usize {
    #[cfg(test)]
    {
        PAGES.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        0
    }
}

// A separate subtotal: never grant catalog work an active-owner allowance.
// Only locator/queue steps and their Store link lookups contribute. Ordinary
// phase/index passes use PAGES as before, without touching this subtotal.
#[cfg(test)]
thread_local! {static CATALOG:std::cell::Cell<usize>=const {std::cell::Cell::new(0)};}
#[cfg(test)]
pub(crate) fn catalog(n: usize) {
    CATALOG.with(|c| c.set(c.get().checked_add(n).expect("test catalog count fits")));
}
#[cfg(test)]
pub(crate) fn catalog_count() -> usize {
    CATALOG.with(std::cell::Cell::get)
}
/// Account one real Store access plus its actual counted radix/split lookup.
/// This guard exists only in test builds, including unwind. It brackets the
/// lookup itself, so a phase read via Transaction::source is NOT attributed.
#[cfg(test)]
pub(crate) struct CatalogLookup(usize);
#[cfg(test)]
impl CatalogLookup {
    pub(crate) fn new() -> Self {
        Self(page_count())
    }
}
#[cfg(test)]
impl Drop for CatalogLookup {
    fn drop(&mut self) {
        catalog(1 + page_count() - self.0);
    }
}

// R3c attribution is independent of phase/active-set allowances. Metadata calls
// count locally; the guard also captures actual raw/radix work delegated by them.
#[cfg(test)]
thread_local! {
    static FREEZE:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static COMMITS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static WRITES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static WINDOW:std::cell::Cell<Option<usize>>=const{std::cell::Cell::new(None)};
    static BAD_ORDER:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
#[inline]
pub(crate) fn freeze_steps(_n: usize) {
    #[cfg(test)]
    FREEZE.with(|c| c.set(c.get().checked_add(_n).unwrap()));
}
#[cfg(test)]
pub(crate) struct FreezeLookup(usize);
#[cfg(test)]
impl FreezeLookup {
    pub(crate) fn new() -> Self {
        Self(input_count())
    }
}
#[cfg(test)]
impl Drop for FreezeLookup {
    fn drop(&mut self) {
        freeze_steps(input_count() - self.0)
    }
}
#[cfg(test)]
pub(crate) fn freeze_count() -> usize {
    FREEZE.with(std::cell::Cell::get)
}
#[cfg(test)]
pub(crate) fn committed() {
    COMMITS.with(|c| c.set(c.get() + 1));
}
#[cfg(test)]
pub(crate) fn freeze_written() {
    WRITES.with(|c| c.set(c.get() + 1));
    WINDOW.with(|w| {
        if let Some(before) = w.get() {
            if COMMITS.with(std::cell::Cell::get) != before + 1 {
                BAD_ORDER.with(|b| b.set(true));
            }
        }
    });
}
#[cfg(test)]
pub(crate) struct FreezeAudit {
    work: usize,
    writes: usize,
    commits: usize,
}
#[cfg(test)]
impl FreezeAudit {
    pub(crate) fn start() -> Self {
        let commits = COMMITS.with(std::cell::Cell::get);
        WINDOW.with(|c| assert!(c.replace(Some(commits)).is_none()));
        BAD_ORDER.with(|c| c.set(false));
        Self {
            work: freeze_count(),
            writes: WRITES.with(std::cell::Cell::get),
            commits,
        }
    }
    pub(crate) fn finish(self) -> (usize, usize, usize, bool) {
        let out = (
            freeze_count() - self.work,
            WRITES.with(std::cell::Cell::get) - self.writes,
            COMMITS.with(std::cell::Cell::get) - self.commits,
            BAD_ORDER.with(std::cell::Cell::get),
        );
        drop(self);
        out
    }
}
#[cfg(test)]
impl Drop for FreezeAudit {
    fn drop(&mut self) {
        WINDOW.with(|c| c.set(None));
    }
}

// R4/R5 isolates relevance (every target) from snapshot work (changed only).
#[cfg(test)]
thread_local! {
    static ASSESSMENT_CHECK:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static ASSESSMENT:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static ASSESSMENT_WRITES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}
#[inline]
pub(crate) fn assessment_check(_n: usize) {
    #[cfg(test)]
    ASSESSMENT_CHECK.with(|c| c.set(c.get().checked_add(_n).unwrap()));
}
#[inline]
pub(crate) fn assessment_steps(_n: usize) {
    #[cfg(test)]
    ASSESSMENT.with(|c| c.set(c.get().checked_add(_n).unwrap()));
}
#[cfg(test)]
pub(crate) fn assessment_counts() -> (usize, usize, usize) {
    (
        ASSESSMENT_CHECK.with(std::cell::Cell::get),
        ASSESSMENT.with(std::cell::Cell::get),
        ASSESSMENT_WRITES.with(std::cell::Cell::get),
    )
}
#[cfg(test)]
pub(crate) struct AssessmentLookup(usize);
#[cfg(test)]
impl AssessmentLookup {
    pub(crate) fn new() -> Self {
        Self(input_count())
    }
}
#[cfg(test)]
impl Drop for AssessmentLookup {
    fn drop(&mut self) {
        assessment_steps(input_count() - self.0);
    }
}
#[cfg(test)]
pub(crate) fn assessment_written() {
    ASSESSMENT_WRITES.with(|c| c.set(c.get() + 1));
    WINDOW.with(|w| {
        if let Some(before) = w.get() {
            if COMMITS.with(std::cell::Cell::get) != before + 1 {
                BAD_ORDER.with(|b| b.set(true));
            }
        }
    });
}

#[cfg(test)]
pub(crate) struct AssessmentCheckLookup(usize);
#[cfg(test)]
impl AssessmentCheckLookup {
    pub(crate) fn new() -> Self {
        Self(input_count())
    }
}
#[cfg(test)]
impl Drop for AssessmentCheckLookup {
    fn drop(&mut self) {
        assessment_check(input_count() - self.0)
    }
}

#[cfg(test)]
thread_local! {static ASSESSMENT_BYTES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
#[inline]
pub(crate) fn assessment_byte() {
    #[cfg(test)]
    ASSESSMENT_BYTES.with(|c| c.set(c.get().checked_add(1).unwrap()));
}
#[cfg(test)]
pub(crate) fn assessment_bytes() -> usize {
    ASSESSMENT_BYTES.with(std::cell::Cell::get)
}
