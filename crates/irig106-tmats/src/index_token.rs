//! Borrowed INT-038 token identity; no pattern matching or numeric field parsing.

use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
};

use crate::{ByteProjection, ProjectionError, Span};

/// INT-038 information notice for redundant leading zeros in an index token.
///
/// The information level is owner-approved; no wire code, rendered message or
/// report ordering is selected here. This never changes the retained spelling
/// or implies that zero/another identity is legal in an entry's range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoncanonicalIndexFinding {
    span: Span,
}

impl NoncanonicalIndexFinding {
    /// Entire original token span, including omitted controls and leading zeros.
    pub fn span(self) -> Span {
        self.span
    }
}

/// A caller-selected decimal index token with borrowed original bytes.
///
/// INT-038 (owner-approved 2026-11-22) uses a canonical digit string, not an
/// integer: strip leading zeros but retain one zero for all-zero input.
/// INT-036 controls are omitted with original offsets retained. Ordinary SP
/// is never trimmed here: a token next to an index separator is not a whole
/// code name. Name/character findings remain independently available.
///
/// This does not locate a standard pattern's index position, qualify a key,
/// establish an entry range or collect document-wide/collision findings. Never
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

    /// Compare ONE canonical nonnegative decimal index identity numerically.
    ///
    /// INT-038 / L3-VAL-003: digit count first, then lexical digit order for
    /// equal lengths. Leading zeros/omitted controls follow existing identity.
    /// No integer conversion, allocation, wrapping or work sized by the number.
    /// A bounded number of linear passes traverses only supplied raw bytes.
    /// Equal agrees with Eq/Hash; raw spans, digits and findings stay unchanged.
    ///
    /// This does not order full keys/tuples or reorder source attributes, prove
    /// a legal index range, evaluate a counter, report compact gaps or parse
    /// INT-055 numeric FIELD VALUES. Caller-retained indexes need host accounting.
    pub fn cmp_numeric(&self, other: &IndexToken<'_>) -> Ordering {
        self.canonical_digits()
            .count()
            .cmp(&other.canonical_digits().count())
            .then_with(|| self.canonical_digits().cmp(other.canonical_digits()))
    }

    /// Lazily emit canonical digits for this identity plus one, without allocation.
    ///
    /// A compact missing interval can use these as an inclusive lower bound.
    /// The view borrows the original token, with a bounded number of passes over
    /// supplied bytes and no integer/big-integer conversion or magnitude expansion.
    /// It creates no observed member, key, legal range or counter verdict and
    /// never changes source spelling/notices. Retained output needs host accounting.
    pub fn successor_digits(&self) -> impl std::iter::FusedIterator<Item = u8> + '_ {
        let pivot = self
            .canonical_digits()
            .enumerate()
            .filter(|(_, byte)| *byte != b'9')
            .map(|(position, _)| position)
            .last();
        pivot
            .is_none()
            .then_some(b'1')
            .into_iter()
            .chain(
                self.canonical_digits()
                    .enumerate()
                    .map(move |(position, byte)| match pivot {
                        Some(p) if position < p => byte,
                        // Construction proves digits; this pivot is not 9.
                        Some(p) if position == p => byte + 1,
                        _ => b'0',
                    }),
            )
            .fuse()
    }

    /// Lazily emit canonical digits for this identity minus one; zero gives None.
    ///
    /// A compact missing interval can use these as an inclusive upper bound.
    /// No allocation, integer conversion, mutation or new observed identity is
    /// involved. This is mathematical endpoint output, never an INT-055 field
    /// parser or approval of any counter operand/range. Caller-retained output
    /// remains in the aggregate retention domain.
    pub fn predecessor_digits(&self) -> Option<impl std::iter::FusedIterator<Item = u8> + '_> {
        let pivot = self
            .canonical_digits()
            .enumerate()
            .filter(|(_, byte)| *byte != b'0')
            .last()?;
        let drop_first = pivot == (0, b'1') && self.canonical_digits().count() > 1;
        Some(
            self.canonical_digits()
                .enumerate()
                .filter_map(move |(position, byte)| {
                    if position == 0 && drop_first {
                        None
                    } else if position < pivot.0 {
                        Some(byte)
                    } else if position == pivot.0 {
                        // The selected digit is 1..=9, so subtraction cannot underflow.
                        Some(byte - 1)
                    } else {
                        Some(b'9')
                    }
                })
                .fuse(),
        )
    }

    /// Request the INT-038 information notice for this token's original span.
    ///
    /// Controls alone are not a spelling difference: comparison uses the
    /// projected digits. Character notices remain independent. This does not
    /// discover index positions or collect normalization-only key collisions.
    pub fn noncanonical_finding(&self) -> Option<NoncanonicalIndexFinding> {
        self.has_leading_zeroes()
            .then_some(NoncanonicalIndexFinding {
                span: self.raw_span(),
            })
    }

    /// Convert the canonical identity to u64 only when every step fits.
    ///
    /// Overflow returns None without wrapping, clipping, truncating, changing
    /// string identity or suppressing its spelling notice. Leading zeros do
    /// not overflow. Success proves representability only, never a legal
    /// index range or numeric-field value; Eq/Hash do not use this conversion.
    pub fn checked_u64(&self) -> Option<u64> {
        self.canonical_digits().try_fold(0_u64, |value, digit| {
            // Construction proved every surviving byte is an ASCII digit.
            value.checked_mul(10)?.checked_add(u64::from(digit - b'0'))
        })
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
