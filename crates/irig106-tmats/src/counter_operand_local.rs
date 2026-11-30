//! Independent raw local checks after exact counter-name evidence; no resolver.
use crate::{
    CounterOperandCandidate, CounterOperandNameRead, CounterOperandNameRelation,
    CounterOperandSourceError, DecimalLocalError, DecimalLocalRead, DecimalLocalRule, DecimalRange,
    ProjectionError, Span, TmatsDocument,
};

/// The outer Exact means only that the NAME is exact. Its value may be locally
/// Accepted, Unavailable or Invalid. NotExact keeps the complete original name
/// observation and proves neither field absence nor Missing/default. This view
/// never selects among repeats, assumes scalar cardinality or supplies usable N.
#[derive(Debug)]
pub enum CounterOperandLocalRead<'d> {
    NotExact(CounterOperandNameRead),
    Exact(DecimalLocalRead<'d>),
}
/// Operation refusal, not a field state. MissingValueSpan means an inconsistent
/// exact-name construction, never a Missing field or permission to default.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterOperandLocalError {
    Name(CounterOperandSourceError),
    MissingValueSpan,
    Decimal(DecimalLocalError),
}
impl<'d> CounterOperandCandidate<'_, 'd, '_, '_> {
    /// #210 stage 4 / INT-041/055: freshly check only this exact candidate's
    /// ORIGINAL framed value span in its receiving document. Range metadata
    /// selects DecimalInteger, never representation inferred from the bytes.
    /// Correct reviewed definition/range/basis remains a separate requirement.
    ///
    /// Each occurrence is independent, including identical, empty or bad values.
    /// Keep all warnings/failures; no repair, index projection, default, selection,
    /// Explicit/usable N, completeness or record eligibility follows. Non-exact
    /// and name-error candidates never read a value. Marker guard precedes both.
    /// No allocation or ledger mutation. Results borrow the original document,
    /// not temporary iterator/candidate controls; retained results need their
    /// own aggregate managed accounting. Numeric enums/hex/binary/float are not
    /// accepted rules here. The retained candidate inventory is unchanged.
    pub fn read_decimal_local(
        &self,
        range: DecimalRange,
    ) -> Result<CounterOperandLocalRead<'d>, CounterOperandLocalError> {
        read_with(self, range, |document, span, range| {
            document.read_decimal_local(span, DecimalLocalRule::range(range))
        })
    }
}
// Private operation seam, never an alternate public reader/source constructor.
fn read_with<'d>(
    candidate: &CounterOperandCandidate<'_, 'd, '_, '_>,
    range: DecimalRange,
    read: impl FnOnce(
        &'d TmatsDocument,
        Span,
        DecimalRange,
    ) -> Result<DecimalLocalRead<'d>, DecimalLocalError>,
) -> Result<CounterOperandLocalRead<'d>, CounterOperandLocalError> {
    candidate
        .document()
        .check_leading_encoding_marker()
        .map_err(|m| {
            CounterOperandLocalError::Name(CounterOperandSourceError::Projection(
                ProjectionError::UnsupportedLeadingMarker(m),
            ))
        })?;
    let name = candidate
        .read()
        .map_err(|e| CounterOperandLocalError::Name(*e))?;
    if !matches!(name,CounterOperandNameRead::Aligned(e) if e.relation()==CounterOperandNameRelation::Exact)
    {
        return Ok(CounterOperandLocalRead::NotExact(*name));
    }
    let span = candidate
        .physical_item()
        .raw_item()
        .region()
        .value_span()
        .ok_or(CounterOperandLocalError::MissingValueSpan)?;
    read(candidate.document(), span, range)
        .map(CounterOperandLocalRead::Exact)
        .map_err(CounterOperandLocalError::Decimal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AdmittedScopedCounterUnion, AsciiIndexPosition as P, CounterIndexSelection,
        CounterOperandBinding, CounterPropertySet, DecimalTokenError, Group, ManagedBudget,
        NamePartPattern, NamePattern,
    };
    fn fixture(
        f: impl FnOnce(
            &AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,
            CounterOperandBinding<'_, 'static>,
        ),
    ) {
        let mut budget = ManagedBudget::new(65536);
        let document =
            TmatsDocument::admit_source(b"G\\106:24;BROKEN;G\\106:24;", &mut budget).unwrap();
        let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let selections =
            [
                CounterIndexSelection::new(pattern, &[], P::PartIndex { part: 0, index: 3 })
                    .unwrap(),
            ];
        let set = CounterPropertySet::new(Group::D, 0, &selections).unwrap();
        let scoped = document
            .admit_scoped_counter_union(set, &[], &mut budget)
            .unwrap();
        // G\106 API-shape/local-range fixture only (106-24R1 Table 9-2 p.9-10).
        let target = [NamePartPattern::new(b"106", 0).unwrap()];
        let binding =
            CounterOperandBinding::new(NamePattern::new(Group::G, false, &target).unwrap(), 0, &[])
                .unwrap();
        f(&scoped, binding)
    }
    #[test]
    fn exact_reader_receives_actual_document_original_value_span_and_caller_range_once() {
        fixture(|scoped, binding| {
            let candidate = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .next()
                .unwrap();
            let range = DecimalRange::new(0, 99).unwrap();
            let mut calls = 0;
            let error = DecimalLocalError::Token(DecimalTokenError::OutOfBounds {
                requested: Span::new(6, 2, scoped.document().source_bytes().len()).unwrap(),
                source_len: scoped.document().source_bytes().len(),
            });
            let result = read_with(&candidate, range, |document, span, supplied| {
                calls += 1;
                assert!(std::ptr::eq(document, scoped.document()));
                assert_eq!(
                    span,
                    Span::new(6, 2, document.source_bytes().len()).unwrap()
                );
                assert_eq!((supplied.min(), supplied.max()), (0, 99));
                Err(error)
            });
            assert_eq!(
                result.unwrap_err(),
                CounterOperandLocalError::Decimal(error)
            );
            assert_eq!(calls, 1);
            let last = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .nth(2)
                .unwrap();
            assert!(
                matches!(last.read_decimal_local(range).unwrap(),CounterOperandLocalRead::Exact(DecimalLocalRead::Accepted(t))if t.raw_bytes()==b"24")
            );
        });
    }
    #[test]
    fn nonexact_and_located_name_error_never_invoke_the_raw_value_reader() {
        fixture(|scoped, binding| {
            let raw = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .nth(1)
                .unwrap();
            let expected = *raw.read().unwrap();
            assert!(
                matches!(read_with(&raw,DecimalRange::new(0,99).unwrap(),|_,_,_|panic!("read raw-only value")),Ok(CounterOperandLocalRead::NotExact(e))if e==expected)
            );
            let candidate = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .next()
                .unwrap()
                .with_test_read_error(CounterOperandSourceError::Projection(
                    ProjectionError::OutOfBounds,
                ));
            assert_eq!(
                read_with(
                    &candidate,
                    DecimalRange::new(0, 99).unwrap(),
                    |_, _, _| panic!("read name-error value")
                )
                .unwrap_err(),
                CounterOperandLocalError::Name(CounterOperandSourceError::Projection(
                    ProjectionError::OutOfBounds
                ))
            );
        });
    }
}
