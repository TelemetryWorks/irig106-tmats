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
