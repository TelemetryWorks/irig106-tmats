//! Raw-field information under INT-036; no decoding, validity or report schema.

use crate::projection::omitted;
use crate::{FramedRegions, Span};

/// Physical field kind, without code-name/keyword recognition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterFieldKind {
    /// Bytes before a terminated region's first colon.
    CodeName,
    /// Bytes after that colon and before its semicolon.
    Value,
}

/// Information-level kinds fixed by INT-036, not wire codes or validity states.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterFindingKind {
    /// All qualifying internal omitted runs in one raw name.
    InternalNameOmissionInformation,
    /// All NUL runs in one raw name or value field.
    NulFieldInformation,
}

/// One field notice, retaining every exact affected run without allocation.
pub struct CharacterFinding<'a> {
    kind: CharacterFindingKind,
    field_kind: CharacterFieldKind,
    field: Span,
    envelope: Span,
    raw: &'a [u8],
    source_len: usize,
}

impl CharacterFinding<'_> {
    /// Information kind; independent kinds are never coalesced by location.
    pub fn kind(&self) -> CharacterFindingKind {
        self.kind
    }
    /// Physical name/value role, not a registry type.
    pub fn field_kind(&self) -> CharacterFieldKind {
        self.field_kind
    }
    /// Entire original field, including unaffected bytes.
    pub fn field_span(&self) -> Span {
        self.field
    }
    /// Enclosing location; gaps may contain unaffected bytes. Use locations for exact runs.
    pub fn span(&self) -> Span {
        self.envelope
    }
    /// Every exact contiguous affected run, in original source coordinates.
    pub fn locations(&self) -> impl Iterator<Item = Span> + '_ {
        Locations::new(self.raw, self.field.start(), self.source_len, self.kind)
            .into_iter()
            .flatten()
    }
}

struct Locations<'a> {
    raw: &'a [u8],
    base: usize,
    source_len: usize,
    kind: CharacterFindingKind,
    cursor: usize,
    limit: usize,
}

impl<'a> Locations<'a> {
    fn new(
        raw: &'a [u8],
        base: usize,
        source_len: usize,
        kind: CharacterFindingKind,
    ) -> Option<Self> {
        // Ch9 9.4.1/9.4.2 (106-24R1 p. 9-2), precise INT-036 policy:
        // name-edge controls/SP are layout; internal SP remains printable.
        let (cursor, limit) = if kind == CharacterFindingKind::InternalNameOmissionInformation {
            let boundary = |&byte: &u8| !omitted(byte) && byte != b' ';
            let first = raw.iter().position(boundary).unwrap_or(raw.len());
            let last = match raw.iter().rposition(boundary) {
                Some(index) => index.checked_add(1)?,
                None => first,
            };
            (first, last)
        } else {
            (0, raw.len())
        };
        Some(Self {
            raw,
            base,
            source_len,
            kind,
            cursor,
            limit,
        })
    }
    fn affected(&self, byte: u8) -> bool {
        match self.kind {
            CharacterFindingKind::InternalNameOmissionInformation => omitted(byte),
            CharacterFindingKind::NulFieldInformation => byte == 0,
        }
    }
}

impl Iterator for Locations<'_> {
    type Item = Span;
    fn next(&mut self) -> Option<Span> {
        loop {
            debug_assert!(self.cursor <= self.limit && self.limit <= self.raw.len());
            let remaining = self.raw.get(self.cursor..self.limit)?;
            let relative = remaining.iter().position(|&byte| self.affected(byte))?;
            let start = self.cursor.checked_add(relative)?;
            let len = self
                .raw
                .get(start..self.limit)?
                .iter()
                .take_while(|&&byte| self.affected(byte))
                .count();
            let end = start.checked_add(len)?;
            debug_assert!(end > start && end <= self.limit);
            self.cursor = end;
            if self.kind == CharacterFindingKind::InternalNameOmissionInformation {
                let left = *self.raw.get(start.checked_sub(1)?)?;
                let right = *self.raw.get(end)?;
                // RFC 20 sections 2/4.1/4.2, cited by INT-036: adjacent
                // survivors must be ASCII printable, including SP. Never look
                // through a high byte to invent that evidence.
                if !(0x20..=0x7e).contains(&left) || !(0x20..=0x7e).contains(&right) {
                    continue;
                }
            }
            return Span::new(self.base.checked_add(start)?, len, self.source_len);
        }
    }
}

fn finding<'a>(
    source: &'a [u8],
    field: Span,
    field_kind: CharacterFieldKind,
    kind: CharacterFindingKind,
) -> Option<CharacterFinding<'a>> {
    let raw = field.get(source)?;
    let mut sites = Locations::new(raw, field.start(), source.len(), kind)?;
    let first = sites.next()?;
    let start = first.start();
    let mut end = start.checked_add(first.get(source)?.len())?;
    for site in sites {
        end = site.start().checked_add(site.get(source)?.len())?;
    }
    Some(CharacterFinding {
        kind,
        field_kind,
        field,
        raw,
        source_len: source.len(),
        envelope: Span::new(start, end.checked_sub(start)?, source.len())?,
    })
}

/// Raw candidate-field notices; even a blocked projection retains this evidence.
///
/// There is one notice per affected name/kind and one NUL notice per affected
/// name/value field, with every exact run retained. Non-fields (empty/layout
/// regions, missing-colon regions and raw-only EOF suffixes) are not promoted
/// into fields. This does not infer encoding or qualify semantic/record use.
pub struct CharacterFindings<'a> {
    source: &'a [u8],
    regions: FramedRegions<'a>,
    pending: [Option<CharacterFinding<'a>>; 3],
}

impl<'a> CharacterFindings<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Self {
        Self {
            source,
            regions: FramedRegions::new(source),
            pending: [None, None, None],
        }
    }
}

impl<'a> Iterator for CharacterFindings<'a> {
    type Item = CharacterFinding<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(notice) = self.pending.iter_mut().find_map(Option::take) {
                return Some(notice);
            }
            let region = self.regions.next()?;
            let (Some(name), Some(value)) = (region.code_name_span(), region.value_span()) else {
                continue;
            };
            use CharacterFieldKind::{CodeName, Value};
            use CharacterFindingKind::{InternalNameOmissionInformation, NulFieldInformation};
            self.pending = [
                finding(self.source, name, CodeName, InternalNameOmissionInformation),
                finding(self.source, name, CodeName, NulFieldInformation),
                finding(self.source, value, Value, NulFieldInformation),
            ];
        }
    }
}

impl std::iter::FusedIterator for CharacterFindings<'_> {}

impl std::fmt::Debug for CharacterFinding<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CharacterFinding")
            .field("kind", &self.kind)
            .field("field_kind", &self.field_kind)
            .field("field_span", &self.field)
            .field("span", &self.envelope)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for CharacterFindings<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CharacterFindings")
            .field("source_len", &self.source.len())
            .field(
                "pending_count",
                &self.pending.iter().filter(|entry| entry.is_some()).count(),
            )
            .finish_non_exhaustive()
    }
}
