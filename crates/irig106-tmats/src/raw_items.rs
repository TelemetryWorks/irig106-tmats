//! Borrowed diagnostic views over physical regions, not parsed/validated items.

use std::borrow::Cow;

use crate::{ByteProjection, FramedRegion, FramedRegions, ProjectionError};

/// One physical raw candidate borrowed from the document's immutable source.
///
/// No key, registry classification, item/revision identity or semantic field
/// state is implied. Decoding is explicit and for labelled display only;
/// it never changes source or cures marker/high-byte/record qualification.
/// Requested decoders use standard-library allocation behaviour; no parser
/// memory-budget or allocation-free decoded-string guarantee is implied.
#[derive(Debug)]
pub struct RawItem<'a> {
    source: &'a [u8],
    region: FramedRegion,
    raw: &'a [u8],
    name: Option<&'a [u8]>,
    value: Option<&'a [u8]>,
}

impl<'a> RawItem<'a> {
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
/// Uses the reviewed INT-035 framing cursor. No candidate is removed for being
/// unknown, malformed, equal to another candidate or a raw-only EOF suffix.
/// This is not a retained parsed item/key/index store or semantic lookup.
#[derive(Debug)]
pub struct RawItems<'a> {
    source: &'a [u8],
    regions: FramedRegions<'a>,
}

impl<'a> RawItems<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Self {
        Self {
            source,
            regions: FramedRegions::new(source),
        }
    }
}

impl<'a> Iterator for RawItems<'a> {
    type Item = RawItem<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        let region = self.regions.next()?;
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
