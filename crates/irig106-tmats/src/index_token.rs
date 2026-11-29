//! Borrowed INT-038 token identity; no pattern matching or numeric field parsing.

use std::hash::{Hash, Hasher};

use crate::{ByteProjection, ProjectionError, Span};

/// A caller-selected decimal index token with borrowed original bytes.
///
/// INT-038 (owner-approved 2026-11-22) uses a canonical digit string, not an
/// integer: strip leading zeros but retain one zero for all-zero input.
/// INT-036 controls are omitted with original offsets retained. Ordinary SP
/// is never trimmed here: a token next to an index separator is not a whole
/// code name. Name/character findings remain independently available.
///
/// This does not locate a standard pattern's index position, qualify a key,
/// establish an entry range or emit normalization/collision findings. Never
/// use this projection to parse numeric FIELD VALUES (INT-055 uses raw bytes).
#[derive(Debug)]
pub struct IndexToken<'a> {
    projection: ByteProjection<'a>,
    skip_zeroes: usize,
}

impl<'a> IndexToken<'a> {
    pub(crate) fn new(source: &'a [u8], span: Span) -> Result<Option<Self>, ProjectionError> {
        // false preserves every SP, including token-edge blanks.
        let projection = ByteProjection::new(source, span, false)?;
        if !projection
            .located_bytes()
            .all(|(_, byte)| byte.is_ascii_digit())
        {
            return Ok(None);
        }
        let count = projection.located_bytes().count();
        if count == 0 {
            return Ok(None);
        }
        let skip_zeroes = projection
            .located_bytes()
            .position(|(_, byte)| byte != b'0')
            .unwrap_or(count - 1);
        Ok(Some(Self {
            projection,
            skip_zeroes,
        }))
    }

    /// Entire selected original token range, including omitted controls/zeros.
    pub fn raw_span(&self) -> Span {
        self.projection.raw_span()
    }

    /// Borrow original bytes; no copied digit string is stored.
    pub fn raw_bytes(&self) -> &'a [u8] {
        self.projection.raw_bytes()
    }

    /// All projected digits, including leading zeros, at absolute source offsets.
    pub fn located_digits(&self) -> impl Iterator<Item = (usize, u8)> + '_ {
        self.projection.located_bytes()
    }

    /// Canonical decimal identity as bytes, without allocation or integer conversion.
    pub fn canonical_digits(&self) -> impl Iterator<Item = u8> + '_ {
        self.located_digits()
            .skip(self.skip_zeroes)
            .map(|(_, byte)| byte)
    }

    /// Whether projected spelling contains redundant leading zeros.
    ///
    /// Controls alone do not trigger INT-038's noncanonical-spelling finding.
    /// This predicate does not emit that finding or establish valid index range.
    pub fn has_leading_zeroes(&self) -> bool {
        self.skip_zeroes != 0
    }
}

impl PartialEq for IndexToken<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.canonical_digits().eq(other.canonical_digits())
    }
}

impl Eq for IndexToken<'_> {}

impl Hash for IndexToken<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for byte in self.canonical_digits() {
            state.write_u8(byte);
        }
        // Prefix-free token boundary: ordered tuples must not flatten 1/23 to 12/3.
        // This is Hash input only, not a stable persisted digest or wire encoding.
        state.write_u8(0xff);
    }
}
