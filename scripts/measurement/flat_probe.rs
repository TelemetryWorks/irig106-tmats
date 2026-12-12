// Independent recursive inventory, copied-source only.
pub(crate) fn measurement_inventory(c: &CoreSetupCandidate) -> usize {
    use std::mem::size_of;
    let c = &c.inner;
    size_of::<CoreSetupCandidate>()
        + c.sequence.pair_capacity() * size_of::<ProvenancedSetupFragment>()
        + c.sequence
            .pairs()
            .iter()
            .map(|p| {
                p.fragment().storage_inventory().text_capacity()
                    + p.provenance().fragment_capacity()
                        * size_of::<crate::SetupProvenanceFragment>()
                    + p.provenance().piece_capacity() * size_of::<crate::SetupProvenancePiece>()
            })
            .sum::<usize>()
        + c.receipts.capacity() * size_of::<Entry<HostPayload>>()
}
