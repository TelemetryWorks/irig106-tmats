//! Private B1b transaction; B1c public exposure remains separately reviewed.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Format1Data, ManagedBudget, SetupJoinFields, SetupPacketOrigin, Span};
    fn observation(seq: u8) -> SetupPacketObservation {
        SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: Some(7),
                packet_ordinal: Some(seq as u64),
                packet_offset: None,
            },
            fields: SetupJoinFields {
                channel: Some(7),
                data_type: Some(1),
                sequence: Some(seq),
                format: Some(false),
                rccver: Some(14),
            },
            raw_csdw: Some([14, 0, 0, 0]),
            text_span: Span::new(40, 4, 80),
        }
    }
    fn scope() -> SetupJoinScope {
        SetupJoinScope {
            same_reviewed_binding: Some(true),
            same_candidate_phase: Some(true),
        }
    }
    fn data() -> Format1Data<'static> {
        static SPANS: &[&[u8]] = &[b"\x0e\x00", b"\x00\x00X:a;"];
        Format1Data::new(SPANS).unwrap()
    }
    fn pieces() -> [SetupSourcePiece; 2] {
        [
            SetupSourcePiece {
                packet_span: Span::new(40, 2, 80).unwrap(),
                block: Some(9),
            },
            SetupSourcePiece {
                packet_span: Span::new(42, 2, 80).unwrap(),
                block: None,
            },
        ]
    }
    fn inventory(c: &MappedCandidate) -> usize {
        size_of::<MappedCandidate>()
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
            + c.receipts.capacity() * size_of::<Receipt>()
    }
    fn snapshot(
        c: &MappedCandidate,
        b: &ManagedBudget,
    ) -> (
        usize,
        usize,
        usize,
        usize,
        usize,
        Vec<(*const u8, *const crate::SetupProvenancePiece)>,
        Vec<Receipt>,
        JoinState,
    ) {
        (
            b.charged(),
            c.sequence.text_len(),
            c.sequence.pairs().as_ptr() as usize,
            c.sequence.pair_capacity(),
            c.receipts.as_ptr() as usize,
            c.sequence
                .pairs()
                .iter()
                .map(|p| {
                    (
                        p.fragment().text_bytes().as_ptr(),
                        p.provenance().pieces().as_ptr(),
                    )
                })
                .collect(),
            c.receipts.clone(),
            c.state,
        )
    }
    #[test]
    fn source_receipts_state_and_charge_advance_together_without_recopy() {
        let mut budget = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut budget).unwrap();
        let source_charge = budget.charged();
        assert_eq!(source_charge, size_of::<MappedCandidate>());
        let event = c
            .append(observation(10), scope(), &data(), &pieces(), &mut budget)
            .unwrap();
        assert_eq!(event.kind(), SetupStreamEventKind::Started);
        let text = c.sequence.pairs()[0].fragment().text_bytes().as_ptr();
        let map = c.sequence.pairs()[0].provenance().pieces().as_ptr();
        c.append(observation(11), scope(), &data(), &pieces(), &mut budget)
            .unwrap();
        let mut unknown = observation(99);
        unknown.fields.channel = None;
        c.observe(unknown, &mut budget).unwrap();
        assert_eq!(
            c.append(observation(12), scope(), &data(), &pieces(), &mut budget)
                .unwrap()
                .kind(),
            SetupStreamEventKind::Joined
        );
        assert_eq!(c.sequence.pairs()[0].fragment().text_bytes().as_ptr(), text);
        assert_eq!(c.sequence.pairs()[0].provenance().pieces().as_ptr(), map);
        assert_eq!(c.sequence.text_len(), 12);
        assert_eq!(c.receipts.len(), 4);
        assert_eq!(
            c.receipts
                .iter()
                .map(|r| r.pair_ordinal)
                .collect::<Vec<_>>(),
            [Some(0), Some(1), None, Some(2)]
        );
        assert_eq!(
            c.receipts
                .iter()
                .map(|r| (r.before, r.after))
                .collect::<Vec<_>>(),
            [(0, 4), (4, 8), (8, 8), (8, 12)]
        );
        assert_eq!(c.receipts[2].event.observation(), unknown);
        assert_eq!(c.state.first_unavailable().unwrap().observation(), unknown);
        assert_eq!(c.state.last(), Some(observation(12)));
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        assert_eq!(budget.charged(), inventory(&c));
        let ranges = c
            .sequence
            .map_range(Span::new(3, 6, 12).unwrap())
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(
            ranges
                .iter()
                .map(|m| (
                    m.fragment_ordinal,
                    m.packet_span.start(),
                    m.packet_span.len(),
                    m.block
                ))
                .collect::<Vec<_>>(),
            [
                (0, 43, 1, None),
                (1, 40, 2, Some(9)),
                (1, 42, 2, None),
                (2, 40, 1, Some(9))
            ]
        );
        let mut ordinary = observation(13);
        ordinary.fields.data_type = Some(17);
        let stop = c.observe(ordinary, &mut budget).unwrap();
        assert_eq!(
            c.append(observation(13), scope(), &data(), &pieces(), &mut budget)
                .unwrap()
                .kind(),
            SetupStreamEventKind::NotJoinable
        );
        assert_eq!(c.state.first_stop(), Some(stop));
        assert_eq!(c.sequence.pairs().len(), 3);
        let charged = c.managed_bytes().unwrap();
        drop(c);
        assert_eq!(budget.charged(), charged);
        budget.try_release(charged).unwrap();
        assert_eq!(budget.charged(), 0);
    }
    #[test]
    fn refused_append_or_receipt_keeps_all_prior_state_and_requires_explicit_retry() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        c.append(observation(10), scope(), &data(), &pieces(), &mut b)
            .unwrap();
        let before = snapshot(&c, &b);
        b.try_set_limit(b.charged()).unwrap();
        assert!(
            c.append(observation(11), scope(), &data(), &pieces(), &mut b)
                .is_err()
        );
        assert!(snapshot(&c, &b) == before);
        let mut unknown = observation(55);
        unknown.fields.channel = None;
        assert!(c.observe(unknown, &mut b).is_err());
        assert!(snapshot(&c, &b) == before);
        let mut other = observation(55);
        other.fields.channel = Some(8);
        assert_eq!(
            c.observe(other, &mut b).unwrap().kind(),
            SetupStreamEventKind::OtherChannel
        );
        assert!(snapshot(&c, &b) == before);
        b.try_set_limit(1 << 20).unwrap();
        c.append(observation(11), scope(), &data(), &pieces(), &mut b)
            .unwrap();
        assert_eq!(c.state.last(), Some(observation(11)));
        assert_eq!(c.receipts.len(), 2);
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        assert_eq!(b.charged(), inventory(&c));
    }
    #[test]
    fn every_preflight_component_is_needed_before_any_builder_runs() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        let d = data();
        let p = pieces();
        let obs = observation(10);
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: 4,
            pieces: &p,
        }];
        let heap = PreparedSetupFragment::new(&d, &input)
            .unwrap()
            .planned_heap_bytes()
            .unwrap();
        let preview = c.state.preview_fragment(obs, scope());
        let total = heap + size_of::<ProvenancedSetupFragment>() + size_of::<Receipt>();
        let before = snapshot(&c, &b);
        for omitted in [
            4,
            heap - 4,
            size_of::<ProvenancedSetupFragment>(),
            size_of::<Receipt>(),
        ] {
            b.try_set_limit(b.charged() + total - omitted).unwrap();
            let e = c
                .finish_with(
                    preview,
                    Some(scope()),
                    Some(Source {
                        data: &d,
                        pieces: &p,
                    }),
                    Some(heap),
                    &mut b,
                    |_| panic!("build before complete peak"),
                )
                .unwrap_err();
            assert!(
                matches!(e,AdmissionError::BudgetExhausted {phase:AdmissionPhase::Preflight,requested:Some(n),..} if n==total)
            );
            assert!(snapshot(&c, &b) == before);
        }
    }
}
