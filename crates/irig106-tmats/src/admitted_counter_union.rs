//! Atomic physical inventory, all property relations and a structural identity union.
use crate::{
    AdmissionPhase, BudgetExhausted, CounterCandidatesAdmissionError as Error, CounterIndexRead,
    CounterPropertyAssessment, CounterPropertySet, DiagnosticParentCompatibility, IndexToken,
    ManagedBudget, RawItem, TmatsDocument,
};
use std::{fmt, iter::FusedIterator, mem::size_of};

/// One original physical header/ordinal, never one invented item per property.
/// Source remains borrowed; this does not authenticate global record identity.
pub struct CounterUnionItem<'d> {
    ordinal: usize,
    item: RawItem<'d>,
}
impl<'d> CounterUnionItem<'d> {
    pub fn physical_ordinal(&self) -> usize {
        self.ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'d> {
        &self.item
    }
}
impl fmt::Debug for CounterUnionItem<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterUnionItem")
            .field("physical_ordinal", &self.ordinal)
            .field("raw_span", &self.item.region().raw_span())
            .finish_non_exhaustive()
    }
}
/// All physical items and ALL per-property results, plus a compact scoped union.
/// ONE admission charges enclosing control and every actual buffer capacity.
/// Source/property/parent backing stays separately in the SAME managed ledger.
/// Drop never refunds; release managed_bytes explicitly after actual release.
/// This is structural observation, not an active/exhaustive member rule, usable
/// counter, same-record/basis/review authority, readiness, coverage or pass.
pub struct AdmittedCounterPropertyUnion<'d, 's, 'p, 'm> {
    items: Vec<CounterUnionItem<'d>>,
    assessments: Vec<CounterPropertyAssessment<'d, 'm>>,
    positions: Vec<usize>,
    properties: CounterPropertySet<'s, 'p, 'm>,
}
impl<'d, 's, 'p, 'm> AdmittedCounterPropertyUnion<'d, 's, 'p, 'm> {
    pub fn physical_items(&self) -> &[CounterUnionItem<'d>] {
        &self.items
    }
    /// Complete physical-major, property-minor relations, including all errors,
    /// unknowns/unassigned/unfinished/no-name/unrelated source evidence.
    pub fn assessments(&self) -> &[CounterPropertyAssessment<'d, 'm>] {
        &self.assessments
    }
    pub fn property_set(&self) -> CounterPropertySet<'s, 'p, 'm> {
        self.properties
    }
    /// A view/request miss only, never semantic absence or rule exclusion.
    pub fn assessments_for(&self, physical: usize) -> Option<&[CounterPropertyAssessment<'d, 'm>]> {
        self.items.get(physical)?;
        let count = self.properties.properties().len();
        let start = physical.checked_mul(count)?;
        self.assessments.get(start..start.checked_add(count)?)
    }
    pub fn physical_capacity(&self) -> usize {
        self.items.capacity()
    }
    pub fn assessment_capacity(&self) -> usize {
        self.assessments.capacity()
    }
    pub fn index_capacity(&self) -> usize {
        self.positions.capacity()
    }
    /// All three actual capacities + enclosing control (including descriptor).
    /// No nested owned heap; borrowed backing is not claimed free.
    pub fn managed_bytes(&self) -> Option<usize> {
        charge(
            self.items.capacity(),
            self.assessments.capacity(),
            self.positions.capacity(),
        )
    }
    pub fn identity_witnesses(
        &self,
    ) -> impl FusedIterator<Item = CounterUnionWitness<'_, 'd, 'm>> + '_ {
        let items = self.items.as_slice();
        let assessments = self.assessments.as_slice();
        self.positions
            .iter()
            .map(move |&p| witness(items, assessments, p))
    }
    /// Canonical governed identities across declared properties for the explicit
    /// scope; retain EVERY original contributor in physical source order. No
    /// value winner or complete membership/coverage/semantic result is supplied.
    pub fn identity_groups(&self) -> impl FusedIterator<Item = CounterUnionGroup<'_, 'd, 'm>> + '_ {
        let items = self.items.as_slice();
        let assessments = self.assessments.as_slice();
        self.positions
            .chunk_by(move |&l, &r| {
                witness(items, assessments, l).token == witness(items, assessments, r).token
            })
            .map(move |positions| CounterUnionGroup {
                items,
                assessments,
                positions,
            })
    }
}
impl fmt::Debug for AdmittedCounterPropertyUnion<'_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedCounterPropertyUnion")
            .field("physical_count", &self.items.len())
            .field("property_count", &self.properties.properties().len())
            .field("assessment_count", &self.assessments.len())
            .field("identity_witness_count", &self.positions.len())
            .finish_non_exhaustive()
    }
}
/// Fresh structural union bound to its actual document and ordered query borrows.
/// Private construction retains even empty/no-positive inputs. This is object
/// identity for this borrow only, NOT record/revision classification, reviewed
/// rule/basis authority, usable effective N, coverage or pass. Foreign query
/// tokens supply identity only; their locations remain query evidence.
///
/// ONE reservation charges enclosing inline + all three actual capacities.
/// The embedded union inventory is a subtotal: release ONLY this owner's full
/// managed_bytes after actual release, never also its embedded union's subtotal.
/// Drop does not refund; backing/property/query retention stays in the SAME ledger.
/// No wrapping/adoption, Default, mutation, extraction or public constructor.
///
/// A document cannot be dropped while the scoped owner is still used:
/// ```compile_fail
/// # use irig106_tmats::{TmatsDocument, CounterPropertySet, IndexToken, ManagedBudget};
/// fn cannot_drop_source(document: TmatsDocument, set: CounterPropertySet<'_, '_, '_>, q: &[&IndexToken<'_>]) {
///     let mut budget = ManagedBudget::new(65536);
///     let owner = document.admit_scoped_counter_union(set, q, &mut budget).unwrap();
///     drop(document);
///     let _ = owner.document();
/// }
/// ```
/// The exact query slice must also remain alive:
/// ```compile_fail
/// # use irig106_tmats::{TmatsDocument, CounterPropertySet, IndexToken, ManagedBudget};
/// fn cannot_drop_query(document: &TmatsDocument, set: CounterPropertySet<'_, '_, '_>, tokens: &[IndexToken<'_>]) {
///     let requested: Vec<_> = tokens.iter().collect();
///     let mut budget = ManagedBudget::new(65536);
///     let owner = document.admit_scoped_counter_union(set, &requested, &mut budget).unwrap();
///     drop(requested);
///     let _ = owner.requested_parents();
/// }
/// ```
/// Query backing is retained even when it comes from another document:
/// ```compile_fail
/// # use irig106_tmats::{TmatsDocument, CounterPropertySet, Span, ManagedBudget};
/// fn cannot_drop_query_backing(document: &TmatsDocument, set: CounterPropertySet<'_, '_, '_>) {
///     let qdoc = TmatsDocument::copy_source(b"1").unwrap();
///     let token = qdoc.index_token(Span::new(0, 1, 1).unwrap()).unwrap().unwrap();
///     let requested = [&token];
///     let mut budget = ManagedBudget::new(65536);
///     let owner = document.admit_scoped_counter_union(set, &requested, &mut budget).unwrap();
///     drop(qdoc);
///     let _ = owner.requested_parents();
/// }
/// ```
/// A positive control: releasing the scoped use first permits releasing inputs.
/// ```no_run
/// # use irig106_tmats::{TmatsDocument, CounterPropertySet, IndexToken, ManagedBudget};
/// fn release_in_order(document: TmatsDocument, set: CounterPropertySet<'_, '_, '_>, tokens: &[IndexToken<'_>]) {
///     let requested: Vec<_> = tokens.iter().collect();
///     let mut budget = ManagedBudget::new(65536);
///     let owner = document.admit_scoped_counter_union(set, &requested, &mut budget).unwrap();
///     let bytes = owner.managed_bytes().unwrap();
///     drop(owner);
///     budget.try_release(bytes).unwrap();
///     drop(requested);
///     drop(document);
/// }
/// ```
pub struct AdmittedScopedCounterUnion<'d, 's, 'p, 'm, 'q> {
    document: &'d TmatsDocument,
    requested: &'q [&'q IndexToken<'q>],
    union: AdmittedCounterPropertyUnion<'d, 's, 'p, 'm>,
}
impl<'d, 's, 'p, 'm, 'q> AdmittedScopedCounterUnion<'d, 's, 'p, 'm, 'q> {
    // Only guard-wiring tests fabricate an impossible marked-document owner.
    // Absent from release; normal construction always verifies its own source.
    #[cfg(test)]
    pub(crate) fn with_test_document<'short>(
        self,
        document: &'short TmatsDocument,
    ) -> AdmittedScopedCounterUnion<'short, 's, 'p, 'm, 'q>
    where
        'd: 'short,
    {
        AdmittedScopedCounterUnion {
            document,
            requested: self.requested,
            union: self.union,
        }
    }

    /// Actual receiving object, never content equality or a persistent record ID.
    pub fn document(&self) -> &'d TmatsDocument {
        self.document
    }
    /// Exact original slice/references in caller order, not reconstructed members.
    pub fn requested_parents(&self) -> &'q [&'q IndexToken<'q>] {
        self.requested
    }
    /// Embedded observation view; its standalone inventory is NOT another refund.
    pub fn union(&self) -> &AdmittedCounterPropertyUnion<'d, 's, 'p, 'm> {
        &self.union
    }
    /// Complete enclosing charge, with embedded headers counted once.
    pub fn managed_bytes(&self) -> Option<usize> {
        charge_for::<Self>(
            self.union.physical_capacity(),
            self.union.assessment_capacity(),
            self.union.index_capacity(),
        )
    }
}
impl fmt::Debug for AdmittedScopedCounterUnion<'_, '_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedScopedCounterUnion")
            .field("source_len", &self.document.source_bytes().len())
            .field("parent_count", &self.requested.len())
            .field("physical_count", &self.union.items.len())
            .field("property_count", &self.union.properties.properties().len())
            .finish_non_exhaustive()
    }
}

pub struct CounterUnionWitness<'i, 'd, 'm> {
    physical: &'i CounterUnionItem<'d>,
    assessment: &'i CounterPropertyAssessment<'d, 'm>,
    token: &'i IndexToken<'d>,
}
impl<'i, 'd, 'm> CounterUnionWitness<'i, 'd, 'm> {
    pub fn physical_item(&self) -> &'i CounterUnionItem<'d> {
        self.physical
    }
    pub fn assessment(&self) -> &'i CounterPropertyAssessment<'d, 'm> {
        self.assessment
    }
    pub fn token(&self) -> &'i IndexToken<'d> {
        self.token
    }
}
impl fmt::Debug for CounterUnionWitness<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterUnionWitness")
            .field("physical_ordinal", &self.physical.ordinal)
            .field("property_ordinal", &self.assessment.property_ordinal())
            .finish_non_exhaustive()
    }
}
pub struct CounterUnionGroup<'i, 'd, 'm> {
    items: &'i [CounterUnionItem<'d>],
    assessments: &'i [CounterPropertyAssessment<'d, 'm>],
    positions: &'i [usize],
}
impl<'i, 'd, 'm> CounterUnionGroup<'i, 'd, 'm> {
    /// First original token supplies identity only; no preferred spelling/value.
    pub fn identity(&self) -> &'i IndexToken<'d> {
        witness(self.items, self.assessments, self.positions[0]).token
    }
    pub fn witnesses(&self) -> impl FusedIterator<Item = CounterUnionWitness<'i, 'd, 'm>> + 'i {
        let items = self.items;
        let assessments = self.assessments;
        self.positions
            .iter()
            .map(move |&p| witness(items, assessments, p))
    }
}
impl fmt::Debug for CounterUnionGroup<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterUnionGroup")
            .field("witness_count", &self.positions.len())
            .finish_non_exhaustive()
    }
}
fn scoped_token<'i, 'd, 'm>(
    a: &'i CounterPropertyAssessment<'d, 'm>,
) -> Option<&'i IndexToken<'d>> {
    let CounterIndexRead::Aligned(e) = a.read().ok()? else {
        return None;
    };
    if e.parent_compatibility() != DiagnosticParentCompatibility::Compatible
        || e.unreadable_parent_count() != 0
    {
        return None;
    }
    e.governed().token()
}
fn eligible<'i>(
    assessments: &'i [CounterPropertyAssessment<'_, '_>],
) -> impl Iterator<Item = usize> + 'i {
    assessments
        .iter()
        .enumerate()
        .filter_map(|(i, a)| scoped_token(a).map(|_| i))
}
fn witness<'i, 'd, 'm>(
    items: &'i [CounterUnionItem<'d>],
    assessments: &'i [CounterPropertyAssessment<'d, 'm>],
    position: usize,
) -> CounterUnionWitness<'i, 'd, 'm> {
    // All references, eligibility and uniqueness are validated before sort/publish;
    // the owner has no mutable buffer access and groups are nonempty chunks.
    let assessment = &assessments[position];
    let physical = &items[assessment.physical_ordinal()];
    let token = scoped_token(assessment).expect("validated counter union position");
    CounterUnionWitness {
        physical,
        assessment,
        token,
    }
}
#[derive(Clone, Copy)]
struct Counts {
    items: usize,
    assessments: usize,
    positives: usize,
}
#[derive(Clone, Copy)]
struct Reserves {
    items: usize,
    assessments: usize,
    index: usize,
}
impl From<Counts> for Reserves {
    fn from(c: Counts) -> Self {
        Self {
            items: c.items,
            assessments: c.assessments,
            index: c.positives,
        }
    }
}
struct Built<'d, 'm> {
    items: Vec<CounterUnionItem<'d>>,
    assessments: Vec<CounterPropertyAssessment<'d, 'm>>,
    positions: Vec<usize>,
}
impl TmatsDocument {
    /// Admit full #202 physical/property evidence and its scoped canonical union
    /// under ONE aggregate reservation. Marker/query guards precede all counts;
    /// actual immutable scans build three flat buffers only after full credit.
    /// Joint actual-capacity reconciliation publishes all or nothing. Refusal
    /// leaves source/prior owners/ledger unchanged, with explicit release/retry.
    /// No payload copy or per-property temporary Vec; metadata stays borrowed,
    /// while query tokens need not outlive admission. Use the SAME aggregate
    /// ledger for backing/metadata and hold any external lock for the whole call.
    /// INT-035–040 / reviewed #200 contract; 106-24R1 Ch9 §9.4.2 / §9.5.1 a.
    /// No rule/record/basis/operand eligibility, complete coverage or pass follows.
    pub fn admit_counter_property_union<'d, 's, 'p, 'm>(
        &'d self,
        properties: CounterPropertySet<'s, 'p, 'm>,
        requested: &[&IndexToken<'_>],
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedCounterPropertyUnion<'d, 's, 'p, 'm>, Error> {
        let c = count_from_document(
            self,
            properties,
            requested,
            (budget.limit(), budget.charged()),
        )?;
        admit_with_builder(properties, c, budget, |c| {
            build_from_document(self, properties, requested, c)
        })
    }
    /// Freshly admit a union with the actual document and exact ordered query.
    /// Marker/query guards precede counting/debit, even for empty/no-name input.
    /// Validate all built physical items against this source's fresh raw regions:
    /// full framing syntax/spans AND raw-subslice pointer identity, not bytes alone.
    /// ONE enclosing-output transaction reserves before allocation and commits
    /// actual capacities before publishing any header/buffers. Refusal restores
    /// the exact ledger; retry/release are explicit and Drop never refunds.
    /// Borrowed property/query/source backing stays separately in the SAME ledger;
    /// a shared ledger's external lock must cover this entire call.
    ///
    /// This fixes only document/query construction origin. It authenticates no
    /// assembled-record identity, reviewed rule/basis, effective count, coverage
    /// or pass. Existing mathematical union views remain mathematical. #207;
    /// INT-038/039/040, 106-24R1 §9.4.2 / §9.5.1 a, Table 9-7 p.9-117 fixtures.
    pub fn admit_scoped_counter_union<'d, 's, 'p, 'm, 'q>(
        &'d self,
        properties: CounterPropertySet<'s, 'p, 'm>,
        requested: &'q [&'q IndexToken<'q>],
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedScopedCounterUnion<'d, 's, 'p, 'm, 'q>, Error> {
        let c = count_from_document(
            self,
            properties,
            requested,
            (budget.limit(), budget.charged()),
        )?;
        admit_scoped_with_builder(self, properties, requested, c, budget, |c| {
            build_from_document(self, properties, requested, c)
        })
    }
}
fn count_from_document(
    document: &TmatsDocument,
    properties: CounterPropertySet<'_, '_, '_>,
    requested: &[&IndexToken<'_>],
    before: (usize, usize),
) -> Result<Counts, Error> {
    let scan = document
        .counter_property_items(properties, requested)
        .map_err(Error::Request)?;
    let mut c = Counts {
        items: 0,
        assessments: 0,
        positives: 0,
    };
    for row in scan {
        c.items = c
            .items
            .checked_add(1)
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
        for a in row.assessments() {
            c.assessments = c
                .assessments
                .checked_add(1)
                .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
            if scoped_token(&a).is_some() {
                c.positives = c
                    .positives
                    .checked_add(1)
                    .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
            }
        }
    }
    Ok(c)
}
fn build_from_document<'d, 'm>(
    document: &'d TmatsDocument,
    properties: CounterPropertySet<'_, '_, 'm>,
    requested: &[&IndexToken<'_>],
    c: Counts,
) -> Result<Built<'d, 'm>, Error> {
    let items = document
        .counter_property_items(properties, requested)
        .map_err(Error::Request)?
        .map(|row| row.into_source_item());
    let assessments = document
        .counter_property_items(properties, requested)
        .map_err(Error::Request)?
        .flat_map(|row| row.into_assessments());
    build_parts(c, items, assessments, c.into())
}
// Receiving-source proof is separate from the old internally consistent union
// proof. In particular, a coherent identical-bytes FOREIGN build must not pass.
fn validate_receiving_source(document: &TmatsDocument, built: &Built<'_, '_>) -> Result<(), Error> {
    let mut expected = document.raw_items();
    for item in &built.items {
        let original = expected.next().ok_or(Error::InconsistentBuild)?;
        if item.item.region() != original.region()
            || !std::ptr::eq(item.item.raw_bytes(), original.raw_bytes())
        {
            return Err(Error::InconsistentBuild);
        }
    }
    if expected.next().is_some() {
        return Err(Error::InconsistentBuild);
    }
    Ok(())
}
fn admit_scoped_with_builder<'d, 's, 'p, 'm, 'q>(
    document: &'d TmatsDocument,
    properties: CounterPropertySet<'s, 'p, 'm>,
    requested: &'q [&'q IndexToken<'q>],
    c: Counts,
    budget: &mut ManagedBudget,
    build: impl FnOnce(Counts) -> Result<Built<'d, 'm>, Error>,
) -> Result<AdmittedScopedCounterUnion<'d, 's, 'p, 'm, 'q>, Error> {
    admit_with_builder_into(
        properties,
        c,
        budget,
        |c| {
            let built = build(c)?;
            validate_receiving_source(document, &built)?;
            Ok(built)
        },
        |union| AdmittedScopedCounterUnion {
            document,
            requested,
            union,
        },
    )
}

fn charge(items: usize, assessments: usize, index: usize) -> Option<usize> {
    charge_for::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>(items, assessments, index)
}
// Private output types contain the union exactly once. Use the complete owner
// inline in BOTH reservation and reconciliation, never a post-build surcharge.
fn charge_for<Output>(items: usize, assessments: usize, index: usize) -> Option<usize> {
    items
        .checked_mul(size_of::<CounterUnionItem<'_>>())?
        .checked_add(assessments.checked_mul(size_of::<CounterPropertyAssessment<'_, '_>>())?)?
        .checked_add(index.checked_mul(size_of::<usize>())?)?
        .checked_add(size_of::<Output>())
}
fn refusal(e: BudgetExhausted, phase: AdmissionPhase) -> Error {
    Error::BudgetExhausted {
        phase,
        limit: e.limit(),
        charged: e.charged(),
        requested: Some(e.requested()),
        overflowed: e.overflowed(),
    }
}
fn overflow(phase: AdmissionPhase, (limit, charged): (usize, usize)) -> Error {
    Error::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
// One generic guarded buffer builder: real exact reserve, first excess stops
// before push, and final count. Only private tests change count/request/iterator.
fn build_buffer<T>(
    count: usize,
    scan: impl Iterator<Item = T>,
    request: usize,
) -> Result<Vec<T>, Error> {
    let mut out = Vec::new();
    out.try_reserve_exact(request).map_err(Error::Allocation)?;
    for value in scan {
        if out.len() == count {
            return Err(Error::InconsistentBuild);
        }
        out.push(value);
    }
    if out.len() != count {
        return Err(Error::InconsistentBuild);
    }
    Ok(out)
}
fn build_parts<'d, 'm>(
    c: Counts,
    items: impl Iterator<Item = (usize, RawItem<'d>)>,
    assessments: impl Iterator<Item = CounterPropertyAssessment<'d, 'm>>,
    r: Reserves,
) -> Result<Built<'d, 'm>, Error> {
    let items = build_buffer(
        c.items,
        items.map(|(ordinal, item)| CounterUnionItem { ordinal, item }),
        r.items,
    )?;
    let assessments = build_buffer(c.assessments, assessments, r.assessments)?;
    let positions = build_buffer(c.positives, eligible(&assessments), r.index)?;
    Ok(Built {
        items,
        assessments,
        positions,
    })
}
fn validate(b: &Built<'_, '_>, c: Counts, properties: usize) -> Result<(), Error> {
    if properties == 0
        || b.items.len() != c.items
        || b.assessments.len() != c.assessments
        || b.positions.len() != c.positives
    {
        return Err(Error::InconsistentBuild);
    }
    for (i, item) in b.items.iter().enumerate() {
        if item.ordinal != i {
            return Err(Error::InconsistentBuild);
        }
    }
    let mut last_aligned = None;
    for (i, a) in b.assessments.iter().enumerate() {
        let physical = i / properties;
        let property = i % properties;
        let item = b.items.get(physical).ok_or(Error::InconsistentBuild)?;
        if a.physical_ordinal() != physical
            || a.property_ordinal() != property
            || a.raw_span() != item.item.region().raw_span()
        {
            return Err(Error::InconsistentBuild);
        }
        if let Ok(CounterIndexRead::Aligned(e)) = a.read() {
            if last_aligned == Some(physical)
                || e.raw_span() != a.raw_span()
                || !std::ptr::eq(e.raw_bytes(), item.item.raw_bytes())
            {
                return Err(Error::InconsistentBuild);
            }
            last_aligned = Some(physical);
        }
    }
    if !b.positions.iter().copied().eq(eligible(&b.assessments)) {
        return Err(Error::InconsistentBuild);
    }
    Ok(())
}
// Production supplies the actual validated metadata-slice length. Only unit
// tests inject another scalar to isolate Cartesian overflow without a huge slice.
fn preflight<Output>(
    c: Counts,
    property_count: usize,
    before: (usize, usize),
) -> Result<usize, Error> {
    let expected = c
        .items
        .checked_mul(property_count)
        .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
    if expected != c.assessments {
        return Err(Error::InconsistentBuild);
    }
    charge_for::<Output>(c.items, c.assessments, c.positives)
        .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))
}
fn admit_with_builder<'d, 's, 'p, 'm>(
    properties: CounterPropertySet<'s, 'p, 'm>,
    c: Counts,
    budget: &mut ManagedBudget,
    build: impl FnOnce(Counts) -> Result<Built<'d, 'm>, Error>,
) -> Result<AdmittedCounterPropertyUnion<'d, 's, 'p, 'm>, Error> {
    admit_with_builder_into(properties, c, budget, build, |union| union)
}
// No public caller can supply this factory or select an arbitrary output size.
// Production finish paths perform infallible control/buffer moves only.
fn admit_with_builder_into<'d, 's, 'p, 'm, Output>(
    properties: CounterPropertySet<'s, 'p, 'm>,
    c: Counts,
    budget: &mut ManagedBudget,
    build: impl FnOnce(Counts) -> Result<Built<'d, 'm>, Error>,
    finish: impl FnOnce(AdmittedCounterPropertyUnion<'d, 's, 'p, 'm>) -> Output,
) -> Result<Output, Error> {
    let count = properties.properties().len();
    let planned = preflight::<Output>(c, count, (budget.limit(), budget.charged()))?;
    let reservation = budget
        .reserve(planned)
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let mut built = build(c)?;
    validate(&built, c, count)?;
    built.positions.sort_unstable_by(|&l, &r| {
        let left = witness(&built.items, &built.assessments, l);
        let right = witness(&built.items, &built.assessments, r);
        left.token
            .cmp_numeric(right.token)
            .then_with(|| left.physical.ordinal.cmp(&right.physical.ordinal))
    });
    let actual = charge_for::<Output>(
        built.items.capacity(),
        built.assessments.capacity(),
        built.positions.capacity(),
    )
    .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(finish(AdmittedCounterPropertyUnion {
        items: built.items,
        assessments: built.assessments,
        positions: built.positions,
        properties,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AsciiIndexPosition, CounterIndexSelection, CounterIndexSelectionError, Group,
        NamePartPattern, NamePattern, ProjectionError,
    };
    fn with_fixture(test: impl FnOnce(&TmatsDocument, CounterPropertySet<'_, '_, 'static>)) {
        let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-1-2:v;D-1\\WI-1-1-1-1:v;").unwrap();
        let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
        let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
        let declared = [
            CounterIndexSelection::new(
                NamePattern::new(Group::D, true, &wp).unwrap(),
                &[],
                AsciiIndexPosition::PartIndex { part: 0, index: 3 },
            )
            .unwrap(),
            CounterIndexSelection::new(
                NamePattern::new(Group::D, true, &wi).unwrap(),
                &[],
                AsciiIndexPosition::PartIndex { part: 0, index: 3 },
            )
            .unwrap(),
        ];
        let set = CounterPropertySet::new(Group::D, 0, &declared).unwrap();
        test(&doc, set);
    }
    fn counts() -> Counts {
        Counts {
            items: 2,
            assessments: 4,
            positives: 2,
        }
    }
    fn items<'d, 's, 'p, 'm>(
        doc: &'d TmatsDocument,
        set: CounterPropertySet<'s, 'p, 'm>,
    ) -> impl Iterator<Item = (usize, RawItem<'d>)> {
        doc.counter_property_items(set, &[])
            .unwrap()
            .map(|r| r.into_source_item())
    }
    fn assessments<'d, 's, 'p, 'm>(
        doc: &'d TmatsDocument,
        set: CounterPropertySet<'s, 'p, 'm>,
    ) -> impl Iterator<Item = CounterPropertyAssessment<'d, 'm>> {
        doc.counter_property_items(set, &[])
            .unwrap()
            .flat_map(|r| r.into_assessments())
    }
    fn build<'d, 's, 'p, 'm>(
        doc: &'d TmatsDocument,
        set: CounterPropertySet<'s, 'p, 'm>,
        c: Counts,
        r: Reserves,
    ) -> Result<Built<'d, 'm>, Error> {
        build_parts(c, items(doc, set), assessments(doc, set), r)
    }
    #[test]
    fn all_four_charge_components_and_seven_arithmetic_stages_refuse_before_build() {
        with_fixture(|_, set| {
            let c = counts();
            let physical = 2 * size_of::<CounterUnionItem<'_>>();
            let associations = 4 * size_of::<CounterPropertyAssessment<'_, '_>>();
            let index = 2 * size_of::<usize>();
            let inline = size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>();
            let total = physical + associations + index + inline;
            for missing in [physical, associations, index, inline] {
                let limit = 7 + total - missing;
                let mut budget = ManagedBudget::new(limit);
                budget.try_add(7).unwrap();
                assert!(
                    matches!(admit_with_builder(set,c,&mut budget,|_|panic!("build before full credit")),Err(Error::BudgetExhausted {phase:AdmissionPhase::Preflight,limit:l,charged:7,requested:Some(n),overflowed:false}) if l==limit && n==total)
                );
                assert_eq!(budget.charged(), 7);
            }
            let physical_over = usize::MAX / size_of::<CounterUnionItem<'_>>() + 1;
            let assoc_over = usize::MAX / (2 * size_of::<CounterPropertyAssessment<'_, '_>>()) + 1;
            let sum_over = usize::MAX
                / (size_of::<CounterUnionItem<'_>>()
                    + 2 * size_of::<CounterPropertyAssessment<'_, '_>>())
                + 1;
            assert!(
                assoc_over
                    .checked_mul(size_of::<CounterUnionItem<'_>>())
                    .is_some()
            );
            assert!(
                (assoc_over * 2)
                    .checked_mul(size_of::<CounterPropertyAssessment<'_, '_>>())
                    .is_none()
            );
            assert!(
                sum_over
                    .checked_mul(size_of::<CounterUnionItem<'_>>())
                    .is_some()
            );
            assert!(
                (sum_over * 2)
                    .checked_mul(size_of::<CounterPropertyAssessment<'_, '_>>())
                    .is_some()
            );
            let near_index = usize::MAX / size_of::<usize>();
            let cases = [
                Counts {
                    items: usize::MAX / 2 + 1,
                    assessments: 0,
                    positives: 0,
                },
                Counts {
                    items: physical_over,
                    assessments: physical_over * 2,
                    positives: 0,
                },
                Counts {
                    items: assoc_over,
                    assessments: assoc_over * 2,
                    positives: 0,
                },
                Counts {
                    items: 0,
                    assessments: 0,
                    positives: near_index + 1,
                },
                Counts {
                    items: sum_over,
                    assessments: sum_over * 2,
                    positives: 0,
                },
                Counts {
                    items: 1,
                    assessments: 2,
                    positives: near_index,
                },
                Counts {
                    items: 0,
                    assessments: 0,
                    positives: near_index,
                },
            ];
            for c in cases {
                let mut budget = ManagedBudget::new(usize::MAX);
                budget.try_add(7).unwrap();
                assert!(matches!(
                    admit_with_builder(set, c, &mut budget, |_| panic!("overflow reached builder")),
                    Err(Error::BudgetExhausted {
                        phase: AdmissionPhase::Preflight,
                        charged: 7,
                        requested: None,
                        overflowed: true,
                        ..
                    })
                ));
                assert_eq!(budget.charged(), 7);
            }
            // Isolate Cartesian overflow from downstream slot-charge overflow:
            // wrapping gives zero associations and a small, otherwise valid charge.
            let c = Counts {
                items: 2,
                assessments: 0,
                positives: 0,
            };
            assert!(charge(c.items, c.assessments, c.positives).is_some());
            assert!(matches!(
                preflight::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>(
                    c,
                    usize::MAX / 2 + 1,
                    (usize::MAX, 7)
                ),
                Err(Error::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(charge(0, 0, 0), Some(inline));
            assert_eq!(charge(2, 4, 2), Some(total));
            println!(
                "counter union pointer_bits={} physical_bytes={} assessment_bytes={} arithmetic_cases=7",
                usize::BITS,
                size_of::<CounterUnionItem<'_>>(),
                size_of::<CounterPropertyAssessment<'_, '_>>()
            );
        });
    }
    #[test]
    fn every_allocation_failure_restores_credit_without_publishing_earlier_buffers() {
        with_fixture(|doc, set| {
            let c = counts();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            for r in [
                Reserves {
                    items: usize::MAX,
                    ..c.into()
                },
                Reserves {
                    assessments: usize::MAX,
                    ..c.into()
                },
                Reserves {
                    index: usize::MAX,
                    ..c.into()
                },
            ] {
                let error =
                    admit_with_builder(set, c, &mut budget, |c| build(doc, set, c, r)).unwrap_err();
                let Error::Allocation(error) = error else {
                    panic!("expected CapacityOverflow")
                };
                let mut reference = Vec::<usize>::new();
                assert_eq!(
                    error.to_string(),
                    reference
                        .try_reserve_exact(usize::MAX)
                        .unwrap_err()
                        .to_string()
                );
                assert_eq!(budget.charged(), 7);
            }
            let error = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
            assert!(
                matches!(admit_with_builder(set,c,&mut budget,|c| {let _private=build_buffer(c.items,items(doc,set),c.items)?;Err(Error::Request(error))}),Err(Error::Request(e)) if e==error)
            );
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn each_buffer_stops_at_first_excess_and_short_buffers_refuse_before_later_allocation() {
        with_fixture(|doc, set| {
            let c = counts();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            for n in [0, 1] {
                assert!(matches!(
                    admit_with_builder(set, c, &mut budget, |_| {
                        let input = items(doc, set).take(n + 1).chain(std::iter::from_fn(|| {
                            panic!("pulled beyond first excess physical item")
                        }));
                        let _ = build_buffer(n, input, n)?;
                        panic!("excess physical input returned success")
                    }),
                    Err(Error::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
                assert!(matches!(
                    admit_with_builder(set, c, &mut budget, |_| {
                        let input =
                            assessments(doc, set)
                                .take(n + 1)
                                .chain(std::iter::from_fn(|| {
                                    panic!("pulled beyond first excess assessment")
                                }));
                        let _ = build_buffer(n, input, n)?;
                        panic!("excess assessment input returned success")
                    }),
                    Err(Error::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
                assert!(matches!(
                    admit_with_builder(set, c, &mut budget, |_| {
                        let input =
                            [0, 3].into_iter().take(n + 1).chain(std::iter::from_fn(|| {
                                panic!("pulled beyond first excess index position")
                            }));
                        let _ = build_buffer(n, input, n)?;
                        panic!("excess index input returned success")
                    }),
                    Err(Error::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
            }
            // Later reserve hooks would fail with Allocation: the earlier short
            // buffer must give InconsistentBuild BEFORE those requests occur.
            assert!(matches!(
                admit_with_builder(set, c, &mut budget, |c| build_parts(
                    c,
                    items(doc, set).take(1),
                    assessments(doc, set),
                    Reserves {
                        assessments: usize::MAX,
                        ..c.into()
                    }
                )),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
            assert!(matches!(
                admit_with_builder(set, c, &mut budget, |c| build_parts(
                    c,
                    items(doc, set),
                    assessments(doc, set).take(3),
                    Reserves {
                        index: usize::MAX,
                        ..c.into()
                    }
                )),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
            assert!(matches!(
                admit_with_builder(
                    set,
                    Counts {
                        assessments: 3,
                        ..c
                    },
                    &mut budget,
                    |_| panic!("bad Cartesian dimensions reached build")
                ),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn bad_physical_association_and_index_links_refuse_before_sorting() {
        with_fixture(|doc, set| {
            let c = counts();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            assert!(matches!(
                admit_with_builder(set, c, &mut budget, |c| {
                    let mut b = build(doc, set, c, c.into())?;
                    b.items[0].ordinal = 1;
                    Ok(b)
                }),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
            for (physical, property) in [(1, 0), (0, 1)] {
                assert!(matches!(
                    admit_with_builder(set, c, &mut budget, |c| {
                        let mut b = build(doc, set, c, c.into())?;
                        let a = b.assessments.remove(0);
                        let span = a.raw_span();
                        b.assessments
                            .insert(0, a.with_test_location(physical, property, span));
                        Ok(b)
                    }),
                    Err(Error::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
            }
            for positions in [[0, 0], [0, 9], [0, 1], [3, 0]] {
                assert!(matches!(
                    admit_with_builder(set, c, &mut budget, |c| {
                        let mut b = build(doc, set, c, c.into())?;
                        b.positions = positions.to_vec();
                        Ok(b)
                    }),
                    Err(Error::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
            }
            // Wrong span with NoFramedName has no Aligned pointer check to mask it.
            let other = TmatsDocument::copy_source(b"BROKEN;").unwrap();
            assert!(matches!(
                admit_with_builder(set, Counts { positives: 1, ..c }, &mut budget, |c| {
                    let mut b = build(doc, set, counts(), counts().into())?;
                    b.assessments[0] = assessments(&other, set).next().unwrap();
                    b.positions = vec![3];
                    assert_eq!(c.positives, 1);
                    Ok(b)
                }),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn foreign_read_source_and_multiple_aligned_properties_never_fabricate_occurrences() {
        with_fixture(|doc, set| {
            let c = counts();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            let foreign = TmatsDocument::copy_source(doc.source_bytes()).unwrap();
            assert!(matches!(
                admit_with_builder(set, c, &mut budget, |c| {
                    let mut b = build(doc, set, c, c.into())?;
                    let read = foreign
                        .raw_items()
                        .next()
                        .unwrap()
                        .select_counter_indices(&set.properties()[0], &[]);
                    let a = b.assessments.remove(0);
                    b.assessments.insert(0, a.with_test_read(read));
                    Ok(b)
                }),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
            // Same original source but forged second Aligned relation; reject,
            // never first-definition-win, dedupe or create a second occurrence.
            assert!(matches!(
                admit_with_builder(set, Counts { positives: 3, ..c }, &mut budget, |_| {
                    let mut b = build(doc, set, c, c.into())?;
                    let read = doc
                        .raw_items()
                        .next()
                        .unwrap()
                        .select_counter_indices(&set.properties()[0], &[]);
                    let a = b.assessments.remove(1);
                    b.assessments.insert(1, a.with_test_read(read));
                    b.positions = vec![0, 1, 3];
                    Ok(b)
                }),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn selector_errors_remain_associations_and_do_not_stop_later_properties_or_rows() {
        with_fixture(|doc, set| {
            let c = Counts {
                positives: 1,
                ..counts()
            };
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            let error = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
            let owner = admit_with_builder(set, c, &mut budget, |c| {
                let scan = assessments(doc, set).enumerate().map(|(i, a)| {
                    if i == 0 {
                        a.with_test_read(Err(error))
                    } else {
                        a
                    }
                });
                build_parts(c, items(doc, set), scan, c.into())
            })
            .unwrap();
            assert_eq!(owner.physical_items().len(), 2);
            assert_eq!(owner.assessments().len(), 4);
            assert_eq!(owner.assessments()[0].read().err(), Some(&error));
            assert_eq!(
                owner.assessments()[0].raw_span(),
                owner.physical_items()[0].raw_item().region().raw_span()
            );
            assert_eq!(
                owner
                    .identity_witnesses()
                    .map(|w| (
                        w.physical_item().physical_ordinal(),
                        w.assessment().property_ordinal()
                    ))
                    .collect::<Vec<_>>(),
                [(1, 1)]
            );
            assert_eq!(budget.charged(), 7 + owner.managed_bytes().unwrap());
        });
    }
    #[test]
    fn spare_capacity_of_each_buffer_refuses_atomically_and_retry_charges_all_once() {
        with_fixture(|doc, set| {
            let c = counts();
            for r in [
                Reserves {
                    items: 8,
                    ..c.into()
                },
                Reserves {
                    assessments: 8,
                    ..c.into()
                },
                Reserves {
                    index: 8,
                    ..c.into()
                },
                Reserves {
                    items: 8,
                    assessments: 8,
                    index: 8,
                },
            ] {
                let mut budget = ManagedBudget::new(65536);
                budget.try_add(7).unwrap();
                let prior = doc
                    .admit_counter_property_union(set, &[], &mut budget)
                    .unwrap();
                let prior_bytes = prior.managed_bytes().unwrap();
                let before = budget.charged();
                let pointers = (
                    prior.physical_items().as_ptr(),
                    prior.assessments().as_ptr(),
                );
                budget
                    .try_set_limit(before + charge(c.items, c.assessments, c.positives).unwrap())
                    .unwrap();
                let actual = charge(r.items, r.assessments, r.index).unwrap();
                assert!(
                    matches!(admit_with_builder(set,c,&mut budget,|c|build(doc,set,c,r)),Err(Error::BudgetExhausted {phase:AdmissionPhase::ActualCapacity,charged,requested:Some(n),overflowed:false,..}) if charged==before && n==actual)
                );
                assert_eq!(budget.charged(), before);
                assert_eq!(
                    (
                        prior.physical_items().as_ptr(),
                        prior.assessments().as_ptr()
                    ),
                    pointers
                );
                assert_eq!(prior.identity_witnesses().count(), 2);
                budget.try_set_limit(before + actual).unwrap();
                let owner =
                    admit_with_builder(set, c, &mut budget, |c| build(doc, set, c, r)).unwrap();
                assert_eq!(
                    (
                        owner.physical_capacity(),
                        owner.assessment_capacity(),
                        owner.index_capacity()
                    ),
                    (r.items, r.assessments, r.index)
                );
                assert_eq!(owner.managed_bytes(), Some(actual));
                assert_eq!(budget.charged(), before + actual);
                assert_eq!(
                    owner
                        .identity_witnesses()
                        .map(|w| w.physical_item().physical_ordinal())
                        .collect::<Vec<_>>(),
                    [1, 0]
                );
                drop(owner);
                assert_eq!(budget.charged(), before + actual);
                budget.try_release(actual).unwrap();
                assert_eq!(budget.charged(), before);
                drop(prior);
                assert_eq!(budget.charged(), before);
                budget.try_release(prior_bytes).unwrap();
                assert_eq!(budget.charged(), 7);
            }
        });
    }

    // A larger TEST-ONLY owner exercises enclosing control accounting. It does
    // not retain a query/document or implement #207's future scoped API.
    #[derive(Debug)]
    struct Enclosing<'d, 's, 'p, 'm> {
        union: AdmittedCounterPropertyUnion<'d, 's, 'p, 'm>,
        controls: [usize; 4],
    }
    fn enclose<'d, 's, 'p, 'm>(
        union: AdmittedCounterPropertyUnion<'d, 's, 'p, 'm>,
    ) -> Enclosing<'d, 's, 'p, 'm> {
        Enclosing {
            union,
            controls: [10, 20, 30, 40],
        }
    }
    fn enclosing_bytes(owner: &Enclosing<'_, '_, '_, '_>) -> usize {
        // Independent actual-capacity inventory, not the production charge helper.
        size_of::<Enclosing<'_, '_, '_, '_>>()
            + owner.union.physical_capacity() * size_of::<CounterUnionItem<'_>>()
            + owner.union.assessment_capacity() * size_of::<CounterPropertyAssessment<'_, '_>>()
            + owner.union.index_capacity() * size_of::<usize>()
    }
    #[test]
    fn enclosing_control_and_each_buffer_are_required_before_build_or_finish() {
        with_fixture(|_, set| {
            let c = counts();
            let inline = size_of::<Enclosing<'_, '_, '_, '_>>();
            let physical = 2 * size_of::<CounterUnionItem<'_>>();
            let associations = 4 * size_of::<CounterPropertyAssessment<'_, '_>>();
            let index = 2 * size_of::<usize>();
            let total = inline + physical + associations + index;
            for missing in [1, physical, associations, index, inline] {
                let mut budget = ManagedBudget::new(7 + total - missing);
                budget.try_add(7).unwrap();
                let finish = std::cell::Cell::new(false);
                let result = admit_with_builder_into(
                    set,
                    c,
                    &mut budget,
                    |_| panic!("enclosing owner built without full credit"),
                    |u| {
                        finish.set(true);
                        enclose(u)
                    },
                );
                assert!(matches!(result, Err(Error::BudgetExhausted {
                    phase: AdmissionPhase::Preflight, charged: 7,
                    requested: Some(n), overflowed: false, ..
                }) if n == total));
                assert!(!finish.get());
                assert_eq!(budget.charged(), 7);
            }
            // Empty owner: fitting the old standalone inline is insufficient.
            let empty = Counts {
                items: 0,
                assessments: 0,
                positives: 0,
            };
            let old = size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>();
            assert!(inline > old);
            for allowance in [old, inline - 1] {
                let mut budget = ManagedBudget::new(7 + allowance);
                budget.try_add(7).unwrap();
                assert!(matches!(admit_with_builder_into(set, empty, &mut budget,
                    |_| panic!("empty enclosing header not reserved"), enclose),
                    Err(Error::BudgetExhausted { phase: AdmissionPhase::Preflight,
                        charged: 7, requested: Some(n), .. }) if n == inline));
                assert_eq!(budget.charged(), 7);
            }
        });
    }
    #[test]
    fn enclosing_inline_overflow_is_isolated_from_the_standalone_charge() {
        with_fixture(|_, set| {
            let old = size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>();
            let index = (usize::MAX - old) / size_of::<usize>();
            let c = Counts {
                items: 0,
                assessments: 0,
                positives: index,
            };
            assert!(charge(0, 0, index).is_some());
            assert_eq!(charge_for::<Enclosing<'_, '_, '_, '_>>(0, 0, index), None);
            let mut budget = ManagedBudget::new(usize::MAX);
            budget.try_add(7).unwrap();
            assert!(matches!(
                admit_with_builder_into(
                    set,
                    c,
                    &mut budget,
                    |_| panic!("enclosing inline overflow reached build"),
                    enclose
                ),
                Err(Error::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
            println!(
                "enclosing union pointer_bits={} standalone_inline={} enclosing_inline={}",
                usize::BITS,
                old,
                size_of::<Enclosing<'_, '_, '_, '_>>()
            );
        });
    }
    #[test]
    fn enclosing_allocation_and_consistency_failures_never_reach_finish() {
        with_fixture(|doc, set| {
            let c = counts();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            for r in [
                Reserves {
                    items: usize::MAX,
                    ..c.into()
                },
                Reserves {
                    assessments: usize::MAX,
                    ..c.into()
                },
                Reserves {
                    index: usize::MAX,
                    ..c.into()
                },
            ] {
                let finish = std::cell::Cell::new(false);
                assert!(matches!(
                    admit_with_builder_into(
                        set,
                        c,
                        &mut budget,
                        |c| build(doc, set, c, r),
                        |u| {
                            finish.set(true);
                            enclose(u)
                        }
                    ),
                    Err(Error::Allocation(_))
                ));
                assert!(!finish.get());
                assert_eq!(budget.charged(), 7);
            }
            for broken in 0..3 {
                let finish = std::cell::Cell::new(false);
                assert!(matches!(
                    admit_with_builder_into(
                        set,
                        c,
                        &mut budget,
                        |c| {
                            let mut b = build(doc, set, c, c.into())?;
                            match broken {
                                0 => b.items[0].ordinal = 1,
                                1 => {
                                    b.assessments.pop();
                                }
                                _ => b.positions[1] = b.positions[0],
                            }
                            Ok(b)
                        },
                        |u| {
                            finish.set(true);
                            enclose(u)
                        }
                    ),
                    Err(Error::InconsistentBuild)
                ));
                assert!(!finish.get());
                assert_eq!(budget.charged(), 7);
            }
        });
    }
    #[test]
    fn enclosing_actual_capacity_refusal_preserves_prior_owner_then_retries_exactly_once() {
        with_fixture(|doc, set| {
            let c = counts();
            let inline = size_of::<Enclosing<'_, '_, '_, '_>>();
            let planned = inline
                + 2 * size_of::<CounterUnionItem<'_>>()
                + 4 * size_of::<CounterPropertyAssessment<'_, '_>>()
                + 2 * size_of::<usize>();
            for r in [
                Reserves {
                    items: 8,
                    ..c.into()
                },
                Reserves {
                    assessments: 8,
                    ..c.into()
                },
                Reserves {
                    index: 8,
                    ..c.into()
                },
                Reserves {
                    items: 8,
                    assessments: 8,
                    index: 8,
                },
            ] {
                let mut budget = ManagedBudget::new(65536);
                budget.try_add(7).unwrap();
                let prior = doc
                    .admit_counter_property_union(set, &[], &mut budget)
                    .unwrap();
                let before = budget.charged();
                let pointers = (
                    prior.items.as_ptr(),
                    prior.assessments.as_ptr(),
                    prior.positions.as_ptr(),
                );
                let actual = inline
                    + r.items * size_of::<CounterUnionItem<'_>>()
                    + r.assessments * size_of::<CounterPropertyAssessment<'_, '_>>()
                    + r.index * size_of::<usize>();
                budget.try_set_limit(before + planned).unwrap();
                let finish = std::cell::Cell::new(0);
                assert!(matches!(admit_with_builder_into(set, c, &mut budget,
                    |c| build(doc, set, c, r), |u| { finish.set(finish.get()+1); enclose(u) }),
                    Err(Error::BudgetExhausted { phase: AdmissionPhase::ActualCapacity,
                        charged, requested: Some(n), overflowed: false, .. }) if charged == before && n == actual));
                assert_eq!(finish.get(), 0);
                assert_eq!(budget.charged(), before);
                assert_eq!(
                    (
                        prior.items.as_ptr(),
                        prior.assessments.as_ptr(),
                        prior.positions.as_ptr()
                    ),
                    pointers
                );
                assert_eq!(
                    prior
                        .identity_witnesses()
                        .map(|w| w.physical_item().physical_ordinal())
                        .collect::<Vec<_>>(),
                    [1, 0]
                );
                budget.try_set_limit(before + actual).unwrap();
                let owner = admit_with_builder_into(
                    set,
                    c,
                    &mut budget,
                    |c| build(doc, set, c, r),
                    |u| {
                        finish.set(finish.get() + 1);
                        enclose(u)
                    },
                )
                .unwrap();
                assert_eq!(finish.get(), 1);
                assert_eq!(owner.controls, [10, 20, 30, 40]);
                assert_eq!(enclosing_bytes(&owner), actual);
                assert_eq!(budget.charged(), before + actual);
                drop(owner);
                assert_eq!(budget.charged(), before + actual);
                budget.try_release(actual).unwrap();
                assert_eq!(budget.charged(), before);
                let prior_bytes = prior.managed_bytes().unwrap();
                drop(prior);
                budget.try_release(prior_bytes).unwrap();
                assert_eq!(budget.charged(), 7);
            }
        });
    }
    #[test]
    fn typed_finish_moves_all_buffers_and_control_without_embedded_inline_double_charge() {
        with_fixture(|doc, set| {
            for empty in [false, true] {
                let c = if empty {
                    Counts {
                        items: 0,
                        assessments: 0,
                        positives: 0,
                    }
                } else {
                    counts()
                };
                let pointers = std::cell::Cell::new(None);
                let mut budget = ManagedBudget::new(65536);
                budget.try_add(7).unwrap();
                let owner = admit_with_builder_into(
                    set,
                    c,
                    &mut budget,
                    |c| {
                        let b = if empty {
                            Built {
                                items: Vec::new(),
                                assessments: Vec::new(),
                                positions: Vec::new(),
                            }
                        } else {
                            build(doc, set, c, c.into())?
                        };
                        pointers.set(Some((
                            b.items.as_ptr(),
                            b.assessments.as_ptr(),
                            b.positions.as_ptr(),
                        )));
                        Ok(b)
                    },
                    enclose,
                )
                .unwrap();
                assert_eq!(
                    Some((
                        owner.union.items.as_ptr(),
                        owner.union.assessments.as_ptr(),
                        owner.union.positions.as_ptr()
                    )),
                    pointers.get()
                );
                assert_eq!(owner.controls, [10, 20, 30, 40]);
                assert!(std::ptr::eq(
                    owner.union.properties.properties(),
                    set.properties()
                ));
                let actual = enclosing_bytes(&owner);
                assert_eq!(budget.charged(), 7 + actual);
                assert_eq!(
                    owner.union.managed_bytes().unwrap() + size_of::<Enclosing<'_, '_, '_, '_>>()
                        - size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>(),
                    actual
                );
                assert_eq!(
                    owner
                        .union
                        .identity_witnesses()
                        .map(|w| w.physical_item().physical_ordinal())
                        .collect::<Vec<_>>(),
                    if empty { vec![] } else { vec![1, 0] }
                );
                drop(owner);
                assert_eq!(budget.charged(), 7 + actual);
                budget.try_release(actual).unwrap();
                assert_eq!(budget.charged(), 7);
            }
        });
    }

    #[test]
    fn scoped_receiving_source_refuses_identical_bytes_foreign_builds_including_raw_only() {
        with_fixture(|doc, set| {
            for source in [doc.source_bytes(), b"BROKEN;;D-1\\WP".as_slice()] {
                let receiving = TmatsDocument::copy_source(source).unwrap();
                let foreign = TmatsDocument::copy_source(source).unwrap();
                assert_eq!(receiving.source_bytes(), foreign.source_bytes());
                assert!(!std::ptr::eq(
                    receiving.source_bytes(),
                    foreign.source_bytes()
                ));
                let c = if source == doc.source_bytes() {
                    counts()
                } else {
                    Counts {
                        items: 3,
                        assessments: 6,
                        positives: 0,
                    }
                };
                let mut budget = ManagedBudget::new(65536);
                budget.try_add(7).unwrap();
                let b = build(&foreign, set, c, c.into()).unwrap();
                // Every old internal relation is valid: only receiving-source identity differs.
                validate(&b, c, set.properties().len()).unwrap();
                assert!(matches!(
                    admit_scoped_with_builder(&receiving, set, &[], c, &mut budget, |_| Ok(b)),
                    Err(Error::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
            }
            // First item is genuinely receiving-source; only the final coherent
            // item/assessment pair comes from the identical foreign document.
            let foreign = TmatsDocument::copy_source(doc.source_bytes()).unwrap();
            let c = counts();
            let b = build_parts(
                c,
                items(doc, set).take(1).chain(items(&foreign, set).skip(1)),
                assessments(doc, set)
                    .take(2)
                    .chain(assessments(&foreign, set).skip(2)),
                c.into(),
            )
            .unwrap();
            validate(&b, c, set.properties().len()).unwrap();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            assert!(matches!(
                admit_scoped_with_builder(doc, set, &[], c, &mut budget, |_| Ok(b)),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn scoped_receiving_source_checks_full_framing_not_just_span_and_pointer() {
        with_fixture(|doc, set| {
            let c = counts();
            for physical in [0, 1] {
                let mut b = build(doc, set, c, c.into()).unwrap();
                let original = doc.raw_items().nth(physical).unwrap();
                let mut fake = doc.source_bytes().to_vec();
                fake[original.region().colon_span().unwrap().start()] = b'X';
                fake[original.region().raw_span().start() + 1] = b':';
                let wrong = crate::FramedRegions::new(&fake).nth(physical).unwrap();
                b.items[physical].item = doc
                    .raw_items()
                    .nth(physical)
                    .unwrap()
                    .with_test_region(wrong);
                assert_eq!(
                    b.items[physical].item.region().raw_span(),
                    original.region().raw_span()
                );
                assert!(std::ptr::eq(
                    b.items[physical].item.raw_bytes(),
                    original.raw_bytes()
                ));
                assert_ne!(b.items[physical].item.region(), original.region());
                validate(&b, c, set.properties().len()).unwrap();
                let mut budget = ManagedBudget::new(65536);
                budget.try_add(7).unwrap();
                assert!(matches!(
                    admit_scoped_with_builder(doc, set, &[], c, &mut budget, |_| Ok(b)),
                    Err(Error::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
            }
            // Same raw span and absent code name, but terminated-no-colon versus EOF.
            let receiving = TmatsDocument::copy_source(b"BROKEN;").unwrap();
            let c = Counts {
                items: 1,
                assessments: 2,
                positives: 0,
            };
            let mut b = build(&receiving, set, c, c.into()).unwrap();
            let wrong = crate::FramedRegions::new(b"BROKENX").next().unwrap();
            let original = receiving.raw_items().next().unwrap();
            b.items[0].item = receiving
                .raw_items()
                .next()
                .unwrap()
                .with_test_region(wrong);
            assert_eq!(original.region().raw_span(), wrong.raw_span());
            assert_eq!(original.region().code_name_span(), wrong.code_name_span());
            assert_ne!(original.region().semicolon_span(), wrong.semicolon_span());
            validate(&b, c, set.properties().len()).unwrap();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            assert!(matches!(
                admit_scoped_with_builder(&receiving, set, &[], c, &mut budget, |_| Ok(b)),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn receiving_source_validation_never_zip_truncates_or_accepts_reordered_items() {
        with_fixture(|doc, set| {
            let c = counts();
            for broken in 0..3 {
                let mut b = build(doc, set, c, c.into()).unwrap();
                match broken {
                    0 => {
                        b.items.pop();
                    }
                    1 => b.items.push(CounterUnionItem {
                        ordinal: 2,
                        item: doc.raw_items().next().unwrap(),
                    }),
                    _ => b.items.swap(0, 1),
                }
                assert!(matches!(
                    validate_receiving_source(doc, &b),
                    Err(Error::InconsistentBuild)
                ));
            }
            let b = build(doc, set, c, c.into()).unwrap();
            validate_receiving_source(doc, &b).unwrap();
        });
    }
    #[test]
    fn actual_scoped_header_reserves_before_builder_and_pins_inline_overflow() {
        with_fixture(|_, set| {
            let doc = TmatsDocument::copy_source(b"").unwrap();
            let c = Counts {
                items: 0,
                assessments: 0,
                positives: 0,
            };
            let old = size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>();
            let inline = size_of::<AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>>();
            assert!(inline > old);
            for allowance in [old, inline - 1] {
                let mut budget = ManagedBudget::new(7 + allowance);
                budget.try_add(7).unwrap();
                assert!(
                    matches!(admit_scoped_with_builder(&doc,set,&[],c,&mut budget, |_|panic!("scoped header not reserved")),Err(Error::BudgetExhausted{phase:AdmissionPhase::Preflight,charged:7,requested:Some(n),..}) if n==inline)
                );
                assert_eq!(budget.charged(), 7);
            }
            let index = (usize::MAX - old) / size_of::<usize>();
            assert!(charge(0, 0, index).is_some());
            assert!(
                charge_for::<AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>>(0, 0, index).is_none()
            );
            let c = Counts {
                positives: index,
                ..c
            };
            let mut budget = ManagedBudget::new(usize::MAX);
            budget.try_add(7).unwrap();
            assert!(matches!(
                admit_scoped_with_builder(&doc, set, &[], c, &mut budget, |_| panic!(
                    "scoped header overflow reached build"
                )),
                Err(Error::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
            println!(
                "scoped union pointer_bits={} inline={}",
                usize::BITS,
                inline
            );
        });
    }
    #[test]
    fn scoped_allocation_and_actual_capacity_refusals_restore_exact_credit_and_prior_binding() {
        with_fixture(|doc, set| {
            let c = counts();
            let mut budget = ManagedBudget::new(65536);
            budget.try_add(7).unwrap();
            let prior = doc
                .admit_scoped_counter_union(set, &[], &mut budget)
                .unwrap();
            let before = budget.charged();
            let pointers = (
                prior.union.items.as_ptr(),
                prior.union.assessments.as_ptr(),
                prior.union.positions.as_ptr(),
            );
            for r in [
                Reserves {
                    items: usize::MAX,
                    ..c.into()
                },
                Reserves {
                    assessments: usize::MAX,
                    ..c.into()
                },
                Reserves {
                    index: usize::MAX,
                    ..c.into()
                },
            ] {
                assert!(matches!(
                    admit_scoped_with_builder(doc, set, &[], c, &mut budget, |c| build(
                        doc, set, c, r
                    )),
                    Err(Error::Allocation(_))
                ));
                assert_eq!(budget.charged(), before);
            }
            for r in [
                Reserves {
                    items: 8,
                    ..c.into()
                },
                Reserves {
                    assessments: 8,
                    ..c.into()
                },
                Reserves {
                    index: 8,
                    ..c.into()
                },
                Reserves {
                    items: 8,
                    assessments: 8,
                    index: 8,
                },
            ] {
                let planned = charge_for::<AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>>(
                    c.items,
                    c.assessments,
                    c.positives,
                )
                .unwrap();
                let actual = charge_for::<AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>>(
                    r.items,
                    r.assessments,
                    r.index,
                )
                .unwrap();
                budget.try_set_limit(before + planned).unwrap();
                assert!(
                    matches!(admit_scoped_with_builder(doc,set,&[],c,&mut budget,|c|build(doc,set,c,r)),Err(Error::BudgetExhausted{phase:AdmissionPhase::ActualCapacity,charged,requested:Some(n),..}) if charged==before && n==actual)
                );
                assert_eq!(budget.charged(), before);
                assert!(std::ptr::eq(prior.document(), doc));
                assert!(prior.requested_parents().is_empty());
                assert_eq!(
                    (
                        prior.union.items.as_ptr(),
                        prior.union.assessments.as_ptr(),
                        prior.union.positions.as_ptr()
                    ),
                    pointers
                );
                budget.try_set_limit(before + actual).unwrap();
                let owner = admit_scoped_with_builder(doc, set, &[], c, &mut budget, |c| {
                    build(doc, set, c, r)
                })
                .unwrap();
                assert!(std::ptr::eq(owner.document(), doc));
                assert_eq!(owner.managed_bytes(), Some(actual));
                assert_eq!(budget.charged(), before + actual);
                drop(owner);
                assert_eq!(budget.charged(), before + actual);
                budget.try_release(actual).unwrap();
                assert_eq!(budget.charged(), before);
            }
            let bytes = prior.managed_bytes().unwrap();
            drop(prior);
            budget.try_release(bytes).unwrap();
            assert_eq!(budget.charged(), 7);
        });
    }
}
