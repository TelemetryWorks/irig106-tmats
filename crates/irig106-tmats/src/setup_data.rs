//! Borrowed logical slicing only; packet routing/evidence remain with the host.

/// A logical DATA extent cannot supply a four-byte Format-1 prefix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format1DataError {
    /// The span lengths cannot be represented in this address space.
    LengthOverflow,
    /// Total DATA is shorter than four bytes; no prefix/text is fabricated.
    ShortData { len: usize },
}

/// Borrowed CSDW bytes and text pieces of already routed Format-1 DATA.
///
/// IRIG 106-24R1 Chapter 11 section 11.2.7.2 / Figure 11-34, p. 11-50:
/// the four-byte CSDW precedes setup text. The caller supplies only core's
/// DATA spans, retaining its facts, integrity evidence and backing ownership
/// alongside them (ADR-0036). This type does not validate packet kind, decode
/// a CSDW layout, interpret trust or admit/retain an assembler run.
///
/// No text is copied, coalesced, decoded or normalized. The span list and its
/// owners remain caller-owned and must outlive this view. This is not an owner
/// inventory, managed-capacity admission or Q22 progress-reserve proof.
pub struct Format1Data<'a> {
    spans: &'a [&'a [u8]],
    data_len: usize,
    csdw: [u8; 4],
}

impl<'a> Format1Data<'a> {
    /// Check the logical length and read exactly four scalar prefix bytes.
    ///
    /// Empty spans are allowed. A CSDW crossing spans is supported without
    /// requiring a contiguous DATA buffer. No payload/span storage is allocated.
    pub fn new(spans: &'a [&'a [u8]]) -> Result<Self, Format1DataError> {
        let data_len = checked_length(spans.iter().map(|span| {
            crate::work_counter::input(1);
            span.len()
        }))
        .ok_or(Format1DataError::LengthOverflow)?;
        if data_len < 4 {
            return Err(Format1DataError::ShortData { len: data_len });
        }
        let mut csdw = [0; 4];
        for (target, byte) in csdw
            .iter_mut()
            .zip(spans.iter().flat_map(|span| span.iter()))
        {
            crate::work_counter::input(1);
            *target = *byte;
        }
        Ok(Self {
            spans,
            data_len,
            csdw,
        })
    }

    /// Original four prefix bytes, with no edition/layout inference.
    pub fn csdw_bytes(&self) -> [u8; 4] {
        self.csdw
    }

    /// Total logical DATA length, including the one CSDW prefix.
    pub fn data_len(&self) -> usize {
        self.data_len
    }

    /// Text length; zero does not establish record completeness.
    pub fn text_len(&self) -> usize {
        // Construction proved the four-byte prefix exists.
        self.data_len - 4
    }

    /// Borrow nonempty text pieces in source order, removing the prefix once.
    ///
    /// Repeated traversal is independent and allocation-free. It never strips
    /// a BOM, control byte, padding or an apparent CSDW in a later span.
    pub fn text_spans(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        let mut remaining_prefix = 4;
        self.spans.iter().filter_map(move |span| {
            crate::work_counter::input(1);
            let skip = remaining_prefix.min(span.len());
            remaining_prefix -= skip;
            let text = span.get(skip..)?;
            (!text.is_empty()).then_some(text)
        })
    }
}

fn checked_length(lengths: impl Iterator<Item = usize>) -> Option<usize> {
    lengths.into_iter().try_fold(0usize, usize::checked_add)
}

impl std::fmt::Debug for Format1Data<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Format1Data")
            .field("span_count", &self.spans.len())
            .field("data_len", &self.data_len)
            .field("csdw", &self.csdw)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Display for Format1DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Format-1 DATA refused: {self:?}")
    }
}
impl std::error::Error for Format1DataError {}

#[cfg(test)]
mod tests {
    use super::checked_length;

    #[test]
    fn logical_length_overflow_is_not_wrapped_or_clipped() {
        // Integer-only seam: no fabricated slices or large allocation.
        for (lengths, expected) in [
            (vec![], Some(0)),
            (vec![0, 4, 0, 6], Some(10)),
            (vec![usize::MAX, 0], Some(usize::MAX)),
            (vec![usize::MAX - 1, 1], Some(usize::MAX)),
            (vec![usize::MAX, 1], None),
            (vec![usize::MAX - 1, 2, 4], None),
        ] {
            assert_eq!(checked_length(lengths.into_iter()), expected);
        }
    }
}
