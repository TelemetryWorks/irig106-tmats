//! Sealed producer read/proof port. No caller snapshot or public extension point.
use super::phase::recipient::ProducerPayload;
use super::*;
pub(super) trait Read: sealed::Read {
    fn identity(&self) -> *const ();
    fn state(&self) -> JoinState;
    fn pair_count(&self) -> usize;
    fn receipt_count(&self) -> usize;
    fn text_len(&self) -> usize;
    fn entry(&self, ordinal: usize) -> Option<&Entry<ProducerPayload>>;
}
impl Read for MappedCandidate<ProducerPayload> {
    fn identity(&self) -> *const () {
        std::ptr::from_ref(self).cast()
    }
    fn state(&self) -> JoinState {
        self.state
    }
    fn pair_count(&self) -> usize {
        self.sequence.pairs.len()
    }
    fn receipt_count(&self) -> usize {
        self.receipts.len()
    }
    fn text_len(&self) -> usize {
        self.sequence.text_len
    }
    fn entry(&self, ordinal: usize) -> Option<&Entry<ProducerPayload>> {
        self.receipts.get(ordinal)
    }
}
pub(super) trait Proof: sealed::Proof {
    fn receipt(&self) -> Receipt;
    fn after_state(&self) -> JoinState;
    fn packet(&self) -> Option<CorePacketSource<'_>>;
    fn validate(&self, receiver: &dyn Read) -> Result<(), AdmissionError>;
}
impl Proof for ValidatedText<'_, ProducerPayload> {
    fn receipt(&self) -> Receipt {
        self.receipt
    }
    fn after_state(&self) -> JoinState {
        self.state
    }
    fn packet(&self) -> Option<CorePacketSource<'_>> {
        self.packet
    }
    fn validate(&self, receiver: &dyn Read) -> Result<(), AdmissionError> {
        if receiver.identity() != self.receiver.cast() {
            return Err(AdmissionError::InconsistentBuild);
        }
        ProducerPayload::validate(
            &self.pending,
            self.packet,
            self.receipt.event.observation(),
            true,
        )
    }
}
pub(super) trait Receipts {
    fn entry(&self, owner: usize, ordinal: usize) -> Option<&Entry<ProducerPayload>>;
}
pub(super) trait ReceiptsMut: Receipts {
    fn entry_mut(&mut self, owner: usize, ordinal: usize) -> Option<&mut Entry<ProducerPayload>>;
}

mod sealed {
    pub trait Read {}
    pub trait Proof {}
    impl Read for super::MappedCandidate<super::ProducerPayload> {}
    impl Read for super::super::strict::Candidate {}
    impl Read for super::super::strict::View<'_> {}
    impl Proof for super::ValidatedText<'_, super::ProducerPayload> {}
    impl Proof for super::super::strict::Ready<'_, '_> {}
}
