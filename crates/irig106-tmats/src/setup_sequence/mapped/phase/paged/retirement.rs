//! Producer-facing catalog. Mutable publication is only through one ready.
mod locator;
mod queues;
use crate::{budget::BudgetReservation, paged_slots::Error};
pub(super) use locator::{Plan as LocatorPlan, Prepared as LocatorPrepared};
pub(super) use queues::{Cursor, Links, Publication, Ready, Run, Selection, Store, Transaction};

// Closed identity registrations. Producer adapters cannot override these
// methods through Store. Split identity remains the ORIGINAL borrowed store.
impl queues::sealed::Identity for crate::paged_slots::PagedSlots<super::Owner> {
    fn identity(&self) -> *const () {
        std::ptr::from_ref(self).cast()
    }
}
impl queues::sealed::Identity for super::SplitLinks<'_, '_> {
    fn identity(&self) -> *const () {
        self.identity
    }
}

pub(super) struct Catalog {
    locator: locator::Locator,
    queues: queues::Queues,
}
impl Catalog {
    pub(super) fn new() -> Self {
        Self {
            locator: locator::Locator::new(),
            queues: queues::Queues::new(),
        }
    }
    pub(super) fn newest(&self, channel: u16) -> Result<Option<usize>, Error> {
        Ok(self.locator.cell(channel)?.and_then(|c| c.newest))
    }
    pub(super) fn plan(&self, channel: u16) -> Result<LocatorPlan, Error> {
        self.locator.plan(channel)
    }
    pub(super) fn prepare(
        &self,
        plan: LocatorPlan,
        r: &BudgetReservation<'_>,
    ) -> Result<LocatorPrepared, Error> {
        self.locator.prepare(plan, r)
    }
    pub(super) fn select(&self, store: &impl Store, kind: Selection) -> Result<Run, Error> {
        self.queues.select(&self.locator, store, kind)
    }
    pub(super) fn transaction<'a, S: Store>(
        &'a mut self,
        store: &'a mut S,
        changed: Option<Run>,
        install: Option<(LocatorPrepared, usize)>,
    ) -> Transaction<'a, S> {
        self.queues
            .transaction(&mut self.locator, store, changed, install)
    }
    pub(super) fn pending(&self) -> usize {
        self.queues.len()
    }
    pub(super) fn heap_bytes(&self) -> usize {
        self.locator.heap_bytes()
    }
    #[cfg(test)]
    pub(super) fn selected(&self, store: &impl Store, kind: Selection) -> Vec<usize> {
        let mut c = self.select(store, kind).unwrap().cursor();
        let mut out = Vec::new();
        while let Some(id) = c.next(store).unwrap() {
            out.push(id);
        }
        out
    }
    #[cfg(test)]
    pub(super) fn expected_backing(channel: u16, prior: &[u16]) -> usize {
        locator::tests::expected_backing(channel, prior)
    }
    #[cfg(test)]
    pub(super) fn snapshot(&self) -> String {
        format!("{:?} {:?}", self.locator, self.queues)
    }
    #[cfg(test)]
    pub(super) fn independent_heap(&self) -> usize {
        locator::tests::heap_inventory(&self.locator)
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) mod fault {
    thread_local! { static MODE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
    pub(crate) fn mode() -> u8 {
        MODE.with(std::cell::Cell::get)
    }
    pub(crate) struct Guard(u8);
    impl Guard {
        pub(crate) fn set(mode: u8) -> Self {
            Self(MODE.with(|c| c.replace(mode)))
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            MODE.with(|c| c.set(self.0));
        }
    }
}
