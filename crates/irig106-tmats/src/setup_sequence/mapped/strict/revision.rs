//! R3c scalar source-bound freeze; the enclosing producer owns the only commit.
use super::super::{framed::FrozenFrames, phase::paged::FreezePermit};
use super::*;
use crate::paged_slots::ScalarIdentity;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::setup_sequence::mapped) struct Descriptor {
    pub(in crate::setup_sequence::mapped) owner: usize,
    pub(in crate::setup_sequence::mapped) pairs: usize,
    pub(in crate::setup_sequence::mapped) receipts: usize,
    pub(in crate::setup_sequence::mapped) frames: FrozenFrames,
}
// Fields are private: only the real producer's permit can create a plan.
#[derive(Clone, Copy, Debug)]
pub(in crate::setup_sequence::mapped) struct FreezePlan {
    receiver: usize,
    descriptor: Descriptor,
    stores: [ScalarIdentity; 3],
}
fn facts(c: &Candidate, owner: usize) -> Result<Descriptor, AdmissionError> {
    crate::work_counter::freeze_steps(4);
    let pairs = c.pairs.len();
    let receipts = c.receipts.len();
    let frames = c.frames.frozen_facts()?;
    if pairs == 0
        || pairs != receipts
        || pairs != frames.contributions()
        || frames
            .terminated()
            .checked_add(usize::from(frames.suffix().is_some()))
            .is_none()
    {
        return Err(AdmissionError::InconsistentBuild);
    }
    Ok(Descriptor {
        owner,
        pairs,
        receipts,
        frames,
    })
}
fn stores(c: &Candidate) -> [ScalarIdentity; 3] {
    crate::work_counter::freeze_steps(3);
    [
        c.pairs.scalar_identity(),
        c.receipts.scalar_identity(),
        c.frames.scalar_identity(),
    ]
}
impl FreezePlan {
    // A read-only prospective projection of THIS staged proof, not a revision
    // accessor or a forged/independent byte owner. Final validate still binds it.
    pub(in crate::setup_sequence::mapped) fn prospective(&self) -> Descriptor {
        self.descriptor
    }

    pub(in crate::setup_sequence::mapped) fn prepare(
        c: &Candidate,
        p: FreezePermit,
    ) -> Result<Self, AdmissionError> {
        #[cfg(test)]
        let _work = crate::work_counter::FreezeLookup::new();
        crate::work_counter::freeze_steps(2);
        if c.frozen.is_some() || p.receiver() != std::ptr::from_ref(c).addr() {
            return Err(AdmissionError::InconsistentBuild);
        }
        Ok(Self {
            receiver: p.receiver(),
            descriptor: facts(c, p.owner())?,
            stores: stores(c),
        })
    }
    pub(in crate::setup_sequence::mapped) fn validate(
        &self,
        c: &Candidate,
        owner: usize,
    ) -> Result<(), AdmissionError> {
        #[cfg(test)]
        let _work = crate::work_counter::FreezeLookup::new();
        crate::work_counter::freeze_steps(3);
        if c.frozen.is_some()
            || self.descriptor.owner != owner
            || self.receiver != std::ptr::from_ref(c).addr()
            || self.descriptor != facts(c, self.descriptor.owner)?
            || self.stores != stores(c)
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        Ok(())
    }
    // Only called after the enclosing commit and all-target validation. No
    // second validation, ledger operation, source walk or allocation remains.
    pub(in crate::setup_sequence::mapped) fn publish(self, c: &mut Candidate) {
        #[cfg(test)]
        let _work = crate::work_counter::FreezeLookup::new();
        crate::work_counter::freeze_steps(1);
        c.frozen = Some(self.descriptor);
        #[cfg(test)]
        crate::work_counter::freeze_written();
    }
    #[cfg(test)]
    pub(in crate::setup_sequence::mapped) fn tamper(&mut self, mode: u8) {
        match mode {
            1 => self.descriptor.pairs += 1,
            2 => self.receiver ^= 1,
            3 => self.stores[0].1 += 1,
            4 => {
                self.descriptor.frames = super::super::framed::Frames::empty()
                    .frozen_facts()
                    .unwrap()
            }
            6 => self.descriptor.owner += 1,
            _ => unreachable!(),
        }
    }
}
impl Candidate {
    pub(in crate::setup_sequence::mapped) fn frozen(&self) -> Option<&Descriptor> {
        self.frozen.as_ref()
    }
}

#[cfg(test)]
impl Ready<'_, '_> {
    pub(in crate::setup_sequence::mapped) fn check_frozen_guard(
        &mut self,
        descriptor: Descriptor,
        w: &mut Work,
    ) -> Result<(), AdmissionError> {
        assert!(self.access.frozen.is_none());
        *self.access.frozen = Some(descriptor);
        let result = self.validate(w);
        *self.access.frozen = None;
        result
    }
}
