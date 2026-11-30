//! Borrowed diagnostic views over physical regions, not parsed/validated items.

use std::borrow::Cow;

use crate::{
    ByteProjection, FramedRegion, NameMatch, NameMatchError, NamePattern, ProjectionError,
};

/// Baseline group identifiers from 106-24R1 Ch9 Table 9-1, p. 9-5.
///
/// A group alone proves no definition, name shape, occurrence, value or link.
/// The original spelling is retained by the containing raw item.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Group {
    G,
    T,
    R,
    M,
    P,
    D,
    B,
    S,
    Q,
    C,
    H,
    V,
    X,
}

/// One physical raw candidate borrowed from the document's immutable source.
///
/// No key, registry classification, item/revision identity or semantic field
/// state is implied. Decoding is explicit and for labelled display only;
/// it never changes source or cures marker/high-byte/record qualification.
/// Requested decoders use standard-library allocation behaviour; no parser
/// memory-budget or allocation-free decoded-string guarantee is implied.
/// Debug prints source spans only; explicit raw/display requests keep their bytes.
pub struct RawItem<'a> {
    source: &'a [u8],
    region: FramedRegion,
    raw: &'a [u8],
    name: Option<&'a [u8]>,
    value: Option<&'a [u8]>,
}

impl<'a> RawItem<'a> {
    // Malformed framing injection only for source-consistency unit tests.
    #[cfg(test)]
    pub(crate) fn with_test_region(mut self, region: FramedRegion) -> Self {
        self.region = region;
        self
    }

    /// Fresh exact ASCII source selection for explicit parent/governed positions.
    /// Marker and parent-query arity guard precede every no-name/data outcome.
    /// Wrong shape/damage/EOF stays Unaligned, never guessed into source slots.
    /// This is syntactic evidence, not a reviewed semantic mapping, member set,
    /// scope readiness, usable counter, coverage, field state or record result.
    /// No allocation/source copy/ledger mutation. O(selected parents × name bytes);
    /// retained source/control/role metadata still needs aggregate host accounting.
    pub fn select_counter_indices<'m>(
        &self,
        selection: &crate::CounterIndexSelection<'_, 'm>,
        requested: &[&crate::IndexToken<'_>],
    ) -> Result<crate::CounterIndexRead<'a, 'm>, crate::CounterIndexSelectionError> {
        crate::counter_indices::select(self.source, self, selection, requested)
    }

    /// Slice-1 diagnostic ASCII delimiter/literal shape, not an index/key read.
    /// Explicit NamePattern metadata must be reviewed by the caller. No parent,
    /// membership, presence or field/record state is assigned. Raw-only EOF uses
    /// the separate diagnostic_eof_name path; this never fabricates a field.
    pub fn probe_ascii_name_shape(
        &self,
        pattern: &NamePattern<'_>,
    ) -> Result<crate::AsciiNameShapeProbe, ProjectionError> {
        crate::ascii_shape::probe(self, pattern)
    }

    /// INT-040 diagnostic slots after freshly proving exact ASCII literal path
    /// and slot arity against caller-reviewed metadata. Empty/bad slots stay in
    /// position; no parent role, key, presence or field state is assigned.
    /// Wrong shape/damage/raw-only EOF stays explicitly Unaligned. The borrowed
    /// iterator allocates nothing and does not borrow the pattern or this view.
    pub fn aligned_ascii_indices(
        &self,
        pattern: &NamePattern<'_>,
    ) -> Result<crate::AsciiIndexRead<'a>, ProjectionError> {
        let probe = self.probe_ascii_name_shape(pattern)?;
        if probe.shape() != crate::AsciiNameShape::ExactShape {
            return Ok(crate::AsciiIndexRead::Unaligned(probe));
        }
        let span = probe.name_span().ok_or(ProjectionError::OutOfBounds)?;
        crate::AsciiIndexSlots::new(self.source, span).map(crate::AsciiIndexRead::Aligned)
    }

    /// Scoped per-item presence evidence against a fully bound reviewed key.
    /// Marker then key/pattern validation precede every no-name/data result.
    /// Exact means an actual terminated canonical name, irrespective of values;
    /// compatible damage is a blocker only when a complete document query has
    /// zero exact items. Unfinished separator/index/arity analysis stays distinct.
    /// Proven family/index exclusions decide first. A failed separator-free
    /// completion witness never excludes alternate unknown splits. No absence,
    /// key repair, value/default selection or INT-031 record authority is implied.
    /// EOF remains raw-only. Query key supplies identity, not imported evidence.
    /// Allocation-free; retain original item/ordinal/findings and charge retained
    /// controls/backing/query storage to the same aggregate owner. Document-wide
    /// reduction, coverage and alternate-split analysis are not supplied here.
    pub fn diagnostic_presence_evidence(
        &self,
        pattern: &NamePattern<'_>,
        key: &NameMatch<'_>,
    ) -> Result<crate::DiagnosticPresenceEvidence, crate::DiagnosticPresenceError> {
        crate::presence_evidence::assess(self.source, self, pattern, key)
    }

    /// Necessary literal-family exclusions from the actual diagnostic name only.
    /// First readable group/literal contradictions and impossible path counts
    /// decide; literal alignment stops at ANY high byte, including in an index.
    /// Never run the wildcard kernel over an assumed split. Open EOF can lack
    /// its unread remainder; a Complete name cannot. NoContradiction is NOT
    /// compatibility/cannot-evaluate/coverage or presence. Apply separate proven
    /// parent exclusions before final scoped readiness. No index/parent binding,
    /// key or counter member is created; EOF remains raw-only and counter exact
    /// family eligibility stays a separate fresh gate. No-name None is not absence.
    /// Marker guard precedes None. Allocation-free, source-driven; no declared
    /// arity/index-value loops, stored pattern or mutation of retained evidence.
    pub fn diagnostic_family_constraint(
        &self,
        pattern: &NamePattern<'_>,
    ) -> Result<Option<crate::DiagnosticFamilyConstraint>, ProjectionError> {
        let (span, end) = if let Some(name) = self.diagnostic_code_name_projection()? {
            (name.raw_span(), crate::DiagnosticLiteralEnd::Complete)
        } else if let Some(eof) = self.diagnostic_eof_name()? {
            (eof.name().raw_span(), eof.name_end())
        } else {
            return Ok(None);
        };
        crate::diagnostic_family::check(self.source, span, end, pattern).map(Some)
    }

    /// Necessary parent-prefix constraints from completed exact components only.
    /// All preceding components must have proven literal/arity/end; never resume
    /// after a damaged, wrong-arity or incomplete component. Earlier facts can
    /// exclude a scope before later analysis. NoContradiction is NOT final scope
    /// compatibility/cannot-evaluate/coverage. No rule relevance/member or usable
    /// key follows. EOF remains raw-only; exact-family counter gate is separate.
    /// Caller-reviewed positions must be declared by the pattern; missing source
    /// proof is unknown, while an undeclared position is a request error. Query
    /// tokens supply identity only, not evidence/authority from another record.
    /// After the encoding guard, request validation precedes ALL no-name/data
    /// outcomes; an invalid request is never silently accepted as no evidence.
    /// No allocation or ledger change; O(parent count × source length), not
    /// numeric values/metadata arity. Retained control/backing need accounting.
    pub fn diagnostic_parent_prefix(
        &self,
        pattern: &NamePattern<'_>,
        parents: &[crate::AsciiIndexPosition],
        requested: &[&crate::IndexToken<'_>],
    ) -> Result<Option<crate::DiagnosticParentPrefixRelation>, crate::DiagnosticParentPrefixError>
    {
        use crate::{DiagnosticLiteralEnd, DiagnosticParentPrefixError as Error};
        let framed = self
            .diagnostic_code_name_projection()
            .map_err(Error::Projection)?;
        crate::diagnostic_parent_prefix::validate(pattern, parents, requested.len())?;
        let (span, end) = if let Some(name) = framed {
            (name.raw_span(), DiagnosticLiteralEnd::Complete)
        } else if let Some(eof) = self.diagnostic_eof_name().map_err(Error::Projection)? {
            (eof.name().raw_span(), eof.name_end())
        } else {
            return Ok(None);
        };
        crate::diagnostic_parent_prefix::check(self.source, span, end, pattern, parents, requested)
            .map(Some)
            .map_err(Error::Projection)
    }

    /// Necessary occurrence-prefix constraint, not full name/family relevance.
    /// INT-040/042: a clean group/index header ending at an actual path separator
    /// can exclude another occurrence despite later damage/wrong arity/EOF.
    /// NoContradiction is NOT a final scoped unknown/compatible/presence verdict.
    /// Only framed names or actual substantive EOF diagnostic names are used;
    /// EOF stays raw-only. No name yields None, never inferred absence. Caller
    /// metadata must declare an occurrence. Marker guard precedes None/errors.
    /// Borrows source only, allocating nothing; retained control/backing still
    /// need owner accounting. Per-path parent proofs/retention remain separate.
    pub fn diagnostic_occurrence_prefix(
        &self,
        pattern: &NamePattern<'_>,
    ) -> Result<Option<crate::DiagnosticOccurrencePrefix<'a>>, crate::DiagnosticOccurrenceError>
    {
        use crate::{
            DiagnosticLiteralEnd, DiagnosticOccurrenceError as Error, DiagnosticOccurrencePrefix,
        };
        let framed = self
            .diagnostic_code_name_projection()
            .map_err(Error::Projection)?;
        if !pattern.has_occurrence() {
            return Err(Error::PatternWithoutOccurrence);
        }
        let (name_span, end) = if let Some(name) = framed {
            (name.raw_span(), DiagnosticLiteralEnd::Complete)
        } else if let Some(eof) = self.diagnostic_eof_name().map_err(Error::Projection)? {
            (eof.name().raw_span(), eof.name_end())
        } else {
            return Ok(None);
        };
        DiagnosticOccurrencePrefix::new(
            self.source,
            self.region.raw_span(),
            name_span,
            end,
            pattern,
        )
        .map(Some)
    }

    /// INT-042 diagnostic evidence from an actual substantive unterminated EOF
    /// suffix only. This never alters the raw-only region or fabricates fields.
    /// Whole-document marker guard precedes terminated/padding-only None results.
    /// No presence/absence, key, parent alignment or record closure is established.
    pub fn diagnostic_eof_name(
        &self,
    ) -> Result<Option<crate::DiagnosticEofName<'a>>, ProjectionError> {
        crate::DiagnosticEofName::new(self.source, self.region)
    }

    /// INT-036/037/042 diagnostic name bytes from the actual framed name only.
    /// Whole-document marker guard runs even for raw-only regions. No framed
    /// name gives None, never a fabricated EOF/malformed field or absence proof.
    /// High bytes remain damaged evidence, not a usable semantic projection.
    /// This does not split components, align parents, repair keys or test presence.
    pub fn diagnostic_code_name_projection(
        &self,
    ) -> Result<Option<crate::DiagnosticNameProjection<'a>>, ProjectionError> {
        if let Some(marker) = crate::encoding::leading_marker(self.source) {
            return Err(ProjectionError::UnsupportedLeadingMarker(marker));
        }
        let Some(span) = self.region.code_name_span() else {
            return Ok(None);
        };
        crate::DiagnosticNameProjection::new(self.source, span).map(Some)
    }

    /// Original component/delimiter spans, including raw-only malformed suffixes.
    pub fn region(&self) -> FramedRegion {
        self.region
    }
    /// Full original region, without omission or decoding.
    pub fn raw_bytes(&self) -> &'a [u8] {
        self.raw
    }
    /// Original name bytes, or None if literal framing supplied no field.
    pub fn raw_code_name(&self) -> Option<&'a [u8]> {
        self.name
    }
    /// Original value bytes; Some(empty) is distinct from no field.
    pub fn raw_value(&self) -> Option<&'a [u8]> {
        self.value
    }
    /// Match an entire guarded name against explicit definition metadata.
    ///
    /// Ch9 section 9.4.2 and Tables 9-2/9-4/9-7 name patterns; INT-036/038.
    /// This is not registry recognition, wildcard lookup or a universal grammar.
    /// Mismatch/raw-only material returns None without exposing a parsed prefix;
    /// source and all independent findings remain retained. Captures allocate
    /// metadata fallibly as source is consumed, never by numeric index value or
    /// supplied pattern arity. No parser-wide resource budget is implied.
    /// A match constructs structural identity only, never field/record validity,
    /// a default occurrence, duplicate winner, counter or extension association.
    pub fn match_name(
        &self,
        pattern: &NamePattern<'_>,
    ) -> Result<Option<NameMatch<'a>>, NameMatchError> {
        let Some(span) = self.region.code_name_span() else {
            return Ok(None);
        };
        if self.group()? != Some(pattern.group()) {
            return Ok(None);
        }
        NameMatch::read(self.source, span, pattern)
    }

    pub(crate) fn probe_name_match(
        &self,
        pattern: &NamePattern<'_>,
    ) -> Result<bool, NameMatchError> {
        let Some(span) = self.region.code_name_span() else {
            return Ok(false);
        };
        if self.group()? != Some(pattern.group()) {
            return Ok(false);
        }
        NameMatch::probe(self.source, span, pattern)
    }

    pub(crate) fn capture_name_exact(
        &self,
        pattern: &NamePattern<'_>,
    ) -> Result<Option<NameMatch<'a>>, NameMatchError> {
        if !self.probe_name_match(pattern)? {
            return Ok(None);
        }
        let Some(span) = self.region.code_name_span() else {
            return Ok(None);
        };
        NameMatch::read_exact(self.source, span, pattern)
    }

    /// Admit one standalone structural capture against the shared ledger.
    ///
    /// Probe the complete name without allocation, reserve measured capture
    /// slots, build with exact reservations and reconcile actual capacity.
    /// Any refusal drops private storage and restores prior charge; nonmatches
    /// return None without a charge. Source/diagnostics and encoding guards are
    /// unchanged. No prefix, automatic buffering/retry or run termination.
    ///
    /// Hold one external ledger lock for the entire operation. After actual
    /// release, explicitly release storage_inventory().managed_capture_bytes();
    /// Drop does not refund. Borrowed document backing is separate. This admits
    /// a standalone capture, not a container transfer, group or qualified record.
    /// Existing match_name/lookup paths remain unbudgeted. No RSS bound follows.
    pub fn admit_name_match(
        &self,
        pattern: &NamePattern<'_>,
        budget: &mut crate::ManagedBudget,
    ) -> Result<Option<NameMatch<'a>>, crate::NameCaptureAdmissionError> {
        let Some(span) = self.region.code_name_span() else {
            return Ok(None);
        };
        if self.group()? != Some(pattern.group()) {
            return Ok(None);
        }
        NameMatch::admit(self.source, span, pattern, budget)
    }

    /// Recognize only the initial group identifier, not a usable name/key.
    ///
    /// Ch9 section 9.4.2, pp. 9-2/3 and section 9.5.1/Table 9-1, p. 9-5:
    /// the single-letter group precedes an occurrence hyphen or path separator.
    /// A lone identifier is recognized too, without claiming a valid name.
    /// A longer literal head (e.g. COMMENT or RR) is not prefix-matched.
    /// INT-036 name projection and the whole-name/document INT-037 guards
    /// run first. All retained bytes, spelling, findings and multiplicity stay
    /// unchanged; unknown groups and raw-only regions return None.
    ///
    /// No remainder grammar is chosen for H/V/X or unknown names. Even an
    /// obviously unfinished remainder can have a recognized group; this never
    /// exposes a partial usable key or implies conformance/association.
    pub fn group(&self) -> Result<Option<Group>, ProjectionError> {
        let Some(span) = self.region.code_name_span() else {
            return Ok(None);
        };
        let projection = ByteProjection::new(self.source, span, true)?;
        let mut bytes = projection.located_bytes().map(|(_, byte)| byte);
        let Some(first) = bytes.next() else {
            return Ok(None);
        };
        if !matches!(bytes.next(), None | Some(b'-' | b'\\')) {
            return Ok(None);
        }
        Ok(match first.to_ascii_uppercase() {
            b'G' => Some(Group::G),
            b'T' => Some(Group::T),
            b'R' => Some(Group::R),
            b'M' => Some(Group::M),
            b'P' => Some(Group::P),
            b'D' => Some(Group::D),
            b'B' => Some(Group::B),
            b'S' => Some(Group::S),
            b'Q' => Some(Group::Q),
            b'C' => Some(Group::C),
            b'H' => Some(Group::H),
            b'V' => Some(Group::V),
            b'X' => Some(Group::X),
            _ => None,
        })
    }

    /// Recognize standalone COMMENT by the entire projected physical name.
    ///
    /// 106-24R1 Ch9 section 9.4.2, p. 9-3 defines standalone COMMENT;
    /// section 9.4.2, p. 9-2 supplies ASCII-insensitive comparison. INT-036
    /// name projection and INT-037 guards run before comparison. A document's
    /// leading marker blocks even a later ASCII name; an affected name's high
    /// byte refuses rather than being discarded or decoded.
    ///
    /// Raw-only regions/suffixes have no name and return false. A true result
    /// recognizes only the name: it creates no occurrence/path, validates no
    /// value/record and suppresses no character or framing findings. Source,
    /// diagnostic display, multiplicity and region boundaries stay unchanged.
    pub fn is_standalone_comment(&self) -> Result<bool, ProjectionError> {
        let Some(span) = self.region.code_name_span() else {
            return Ok(false);
        };
        let projection = ByteProjection::new(self.source, span, true)?;
        Ok(projection
            .located_bytes()
            .map(|(_, byte)| byte.to_ascii_uppercase())
            .eq(b"COMMENT".iter().copied()))
    }

    /// Explicit UTF-8 lossy name display (ADR-0003), not semantic interpretation.
    pub fn code_name_as_str_lossy(&self) -> Option<Cow<'a, str>> {
        self.name.map(String::from_utf8_lossy)
    }
    /// Explicit UTF-8 lossy value display; raw bytes and validity stay unchanged.
    pub fn value_as_str_lossy(&self) -> Option<Cow<'a, str>> {
        self.value.map(String::from_utf8_lossy)
    }
    /// Explicit Latin-1 name display, never an encoding guess or ASCII acceptance.
    pub fn code_name_as_latin1(&self) -> Option<String> {
        self.name.map(latin1)
    }
    /// Allocate explicit Latin-1 value display, including C1 controls (not Windows-1252).
    pub fn value_as_latin1(&self) -> Option<String> {
        self.value.map(latin1)
    }
}

// ADR-0003/INT-037 permit caller-requested display conversion, not semantic
// decoding. Decoded strings are never stored back into the source/document.
fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

/// Borrowed physical views, preserving every region's input order/multiplicity.
///
/// Borrows the document's stored INT-035 physical frame spans. No candidate
/// is removed for being unknown, malformed, equal to another candidate or a
/// raw-only EOF suffix. This is not a derived-key index or semantic lookup.
pub struct RawItems<'a> {
    source: &'a [u8],
    regions: std::slice::Iter<'a, FramedRegion>,
}

impl<'a> RawItems<'a> {
    pub(crate) fn new(source: &'a [u8], regions: &'a [FramedRegion]) -> Self {
        Self {
            source,
            regions: regions.iter(),
        }
    }
}

impl<'a> Iterator for RawItems<'a> {
    type Item = RawItem<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        let region = *self.regions.next()?;
        let raw = region.raw_span().get(self.source)?;
        let name = match region.code_name_span() {
            Some(span) => Some(span.get(self.source)?),
            None => None,
        };
        let value = match region.value_span() {
            Some(span) => Some(span.get(self.source)?),
            None => None,
        };
        Some(RawItem {
            source: self.source,
            region,
            raw,
            name,
            value,
        })
    }
}

impl std::iter::FusedIterator for RawItems<'_> {}

impl std::fmt::Debug for RawItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RawItem")
            .field("raw_span", &self.region.raw_span())
            .field("code_name_span", &self.region.code_name_span())
            .field("value_span", &self.region.value_span())
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for RawItems<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RawItems")
            .field("source_len", &self.source.len())
            .field("remaining_regions", &self.regions.len())
            .finish_non_exhaustive()
    }
}
