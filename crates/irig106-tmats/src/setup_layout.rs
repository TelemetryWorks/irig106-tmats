//! R1b: source/context-bound physical fields, never join or record authority.
use crate::{
    CorePacketSource, Span,
    source_observation::{CoreSetupObservation, ProjectionError},
};
use std::fmt;

/// Exact inspected edition, not an Irig106Version code or rule-basis alias.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ExactSetupLayout {
    V04,
    V05,
    V07,
    V09,
    V11,
    V13,
    V15,
    V17,
    V19,
    V20,
    V22,
    V23,
    V24,
    V24R1,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Shape {
    Reserved,
    Ch10NoFrmt,
    Ch10Frmt,
    RccFrmt,
}
#[derive(Debug)]
pub(crate) struct LayoutSource {
    pub(crate) edition: &'static str,
    pub(crate) section: &'static str,
    pub(crate) figure: &'static str,
    pub(crate) printed_pages: &'static str,
    pub(crate) sha256: &'static str,
    pub(crate) byte_order: &'static str,
}
#[derive(Debug)]
pub(crate) struct LayoutDescriptor {
    edition: ExactSetupLayout,
    shape: Shape,
    source: LayoutSource,
}
impl LayoutDescriptor {
    pub(crate) fn edition(&self) -> ExactSetupLayout {
        self.edition
    }
    pub(crate) fn source(&self) -> &LayoutSource {
        &self.source
    }
}
impl ExactSetupLayout {
    pub(crate) fn descriptor(self) -> &'static LayoutDescriptor {
        &DESCRIPTORS[self as usize]
    }
}
// Physical source rules, not active Chapter-9 registry rows. Exact PDF hashes
// and per-edition CSDW + orientation citations are rechecked in the R1b note.
static DESCRIPTORS: [LayoutDescriptor; 14] = [
    LayoutDescriptor {
        edition: ExactSetupLayout::V04,
        shape: Shape::Reserved,
        source: LayoutSource {
            edition: "106-04",
            section: "10.6.7.1 / 10.6.7.2.2",
            figure: "10-34",
            printed_pages: "10-48",
            sha256: "a75ef16a77ecb4838c0c9678b7d483049e84c94d7a49a3edb7f7199ce98914c8",
            byte_order: "10.6.1 / Fig.10-5 p.10-17",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V05,
        shape: Shape::Reserved,
        source: LayoutSource {
            edition: "106-05",
            section: "10.6.7.2",
            figure: "10-34b",
            printed_pages: "10-55",
            sha256: "7aa84ef996df5ecd59da4159b82415ef2ba791a81dd20266c7d96a29adbf6bae",
            byte_order: "10.5.3.2 / Table10-5 p.10-15",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V07,
        shape: Shape::Ch10NoFrmt,
        source: LayoutSource {
            edition: "106-07",
            section: "10.6.7.2 a",
            figure: "10-50",
            printed_pages: "10-71--72",
            sha256: "50d125bc744001d803dcb8cadcb5c2038940ca980098afeb0ebcd25601d8e582",
            byte_order: "10.5.3.2 p.10-24",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V09,
        shape: Shape::Ch10Frmt,
        source: LayoutSource {
            edition: "106-09",
            section: "10.6.7.2 a",
            figure: "10-50",
            printed_pages: "10-67--68",
            sha256: "1f93423591c43277009762c31c816358aead90bea9b570a4afc4c68e84ee0ec6",
            byte_order: "10.5.3.2 p.10-23",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V11,
        shape: Shape::Ch10Frmt,
        source: LayoutSource {
            edition: "106-11",
            section: "10.6.7.2 a",
            figure: "10-54",
            printed_pages: "10-67--68",
            sha256: "8cef16928df5d3f93dfff6f95806e9923b41927413090b0844bf28313065c7a7",
            byte_order: "10.5.3.2 p.10-23",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V13,
        shape: Shape::Ch10Frmt,
        source: LayoutSource {
            edition: "106-13",
            section: "10.6.7.2 a",
            figure: "10-36",
            printed_pages: "10-66--67",
            sha256: "e3740c7ac3099236f4e97cbe5b84c169340e6d4a4222769619e83ea0f8176fde",
            byte_order: "10.5.3.2 p.10-21",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V15,
        shape: Shape::Ch10Frmt,
        source: LayoutSource {
            edition: "106-15",
            section: "10.6.7.2 a",
            figure: "10-36",
            printed_pages: "10-63--64",
            sha256: "cace968a4a796a56895eff36073840ae2db3a9c57dd33794d0c348e95fe0c204",
            byte_order: "10.5.3.2 p.10-20",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V17,
        shape: Shape::RccFrmt,
        source: LayoutSource {
            edition: "106-17",
            section: "11.2.7.2 a",
            figure: "11-31",
            printed_pages: "11-44--45",
            sha256: "7297c782e0368e72ac783a72edccaa04eed28a8ea0e8ab7c61ea39379f516750",
            byte_order: "11.1 p.11-1",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V19,
        shape: Shape::RccFrmt,
        source: LayoutSource {
            edition: "106-19",
            section: "11.2.7.2 a",
            figure: "11-32",
            printed_pages: "11-46--47",
            sha256: "ac06990ab1b98594cf70fd82815ae2d1efb6d7fb58bf329cf2dcc71a8b64ad9d",
            byte_order: "11.1 p.11-1",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V20,
        shape: Shape::RccFrmt,
        source: LayoutSource {
            edition: "106-20",
            section: "11.2.7.2 a",
            figure: "11-32",
            printed_pages: "11-46--47",
            sha256: "e66370ce21b4ed44ed45f32e4785667398cf401e358f03e6f07494f06615748d",
            byte_order: "11.1 p.11-1",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V22,
        shape: Shape::RccFrmt,
        source: LayoutSource {
            edition: "106-22",
            section: "11.2.7.2 a",
            figure: "11-34",
            printed_pages: "11-50--51",
            sha256: "e3e85ed09ddec95d49e9e1851ac4234b5df35b6340d9d91f355b1c598543d0a6",
            byte_order: "11.1 p.11-1",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V23,
        shape: Shape::RccFrmt,
        source: LayoutSource {
            edition: "106-23",
            section: "11.2.7.2 a",
            figure: "11-34",
            printed_pages: "11-50--51",
            sha256: "ed30d02fe27cd89d9172ada824251fd6cd748bc87cb63c15f371152fa3274781",
            byte_order: "11.1 p.11-1",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V24,
        shape: Shape::RccFrmt,
        source: LayoutSource {
            edition: "106-24",
            section: "11.2.7.2 a",
            figure: "11-34",
            printed_pages: "11-50--51",
            sha256: "d26e7926f4b2e7977df5e6210044cfc0d4c1191d45a66b71da2d530bf68de6a8",
            byte_order: "11.1 p.11-1",
        },
    },
    LayoutDescriptor {
        edition: ExactSetupLayout::V24R1,
        shape: Shape::RccFrmt,
        source: LayoutSource {
            edition: "106-24R1",
            section: "11.2.7.2 a",
            figure: "11-34",
            printed_pages: "11-50--51",
            sha256: "0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e",
            byte_order: "11.1 p.11-1",
        },
    },
];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LayoutRequest {
    Supported(ExactSetupLayout),
    Unsupported(u32),
}
/// Explicit caller premise: label/key are retained provenance, not authority.
pub struct LayoutPremise<'a> {
    request: LayoutRequest,
    input: Option<u64>,
    label: &'a str,
}
impl<'a> LayoutPremise<'a> {
    /// Retain one explicit physical packet-layout premise; labels are not authority.
    pub fn supported(layout: ExactSetupLayout, input: Option<u64>, label: &'a str) -> Self {
        Self::caller(LayoutRequest::Supported(layout), input, label)
    }
    /// Retain an opaque unsupported physical-layout declaration without guessing.
    pub fn unsupported(raw: u32, input: Option<u64>, label: &'a str) -> Self {
        Self::caller(LayoutRequest::Unsupported(raw), input, label)
    }
    /// Supported physical layout, if supplied.
    pub fn layout(&self) -> Option<ExactSetupLayout> {
        match self.request {
            LayoutRequest::Supported(e) => Some(e),
            _ => None,
        }
    }
    /// Opaque unsupported declaration, if supplied.
    pub fn unsupported_raw(&self) -> Option<u32> {
        match self.request {
            LayoutRequest::Unsupported(n) => Some(n),
            _ => None,
        }
    }

    pub(crate) fn caller(request: LayoutRequest, input: Option<u64>, label: &'a str) -> Self {
        Self {
            request,
            input,
            label,
        }
    }
    pub(crate) fn request(&self) -> LayoutRequest {
        self.request
    }
    pub fn input_key(&self) -> Option<u64> {
        self.input
    }
    pub fn label(&self) -> &'a str {
        self.label
    }
}
impl fmt::Debug for LayoutPremise<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Premise")
            .field("layout", &self.layout())
            .field("unsupported_raw", &self.unsupported_raw())
            .field("input", &self.input)
            .field("label_bytes", &self.label.len())
            .finish()
    }
}
/// Borrow every explicit premise, including duplicate or contradictory claims.
/// No selected/verified flag and no discovery from header/payload/size policy.
pub struct SetupLayoutContext<'a> {
    premises: &'a [LayoutPremise<'a>],
    selected: std::sync::OnceLock<Result<&'static LayoutDescriptor, LayoutReadError>>,
}
impl<'a> SetupLayoutContext<'a> {
    pub fn explicit(premises: &'a [LayoutPremise<'a>]) -> Self {
        Self {
            premises,
            selected: std::sync::OnceLock::new(),
        }
    }
    pub fn premises(&self) -> &'a [LayoutPremise<'a>] {
        self.premises
    }
    pub fn label(&self) -> &'static str {
        "explicit packet-format context premise; not authenticated edition discovery"
    }
    pub(crate) fn resolve_once(&self) {
        self.selected.get_or_init(|| self.select_uncached());
    }
    pub(crate) fn select(&self) -> Result<&'static LayoutDescriptor, LayoutReadError> {
        self.selected
            .get()
            .copied()
            .unwrap_or_else(|| self.select_uncached())
    }
    fn select_uncached(&self) -> Result<&'static LayoutDescriptor, LayoutReadError> {
        let first = self
            .premises
            .first()
            .ok_or(LayoutReadError::MissingContext)?;
        for (position, premise) in self.premises.iter().enumerate() {
            crate::work_counter::input(1);
            if let LayoutRequest::Unsupported(raw) = premise.request {
                return Err(LayoutReadError::Unsupported { position, raw });
            }
        }
        let edition = match first.request {
            LayoutRequest::Supported(e) => e,
            LayoutRequest::Unsupported(raw) => {
                return Err(LayoutReadError::Unsupported { position: 0, raw });
            }
        };
        for (second, premise) in self.premises.iter().enumerate().skip(1) {
            crate::work_counter::input(1);
            if let LayoutRequest::Supported(other) = premise.request {
                if other != edition {
                    return Err(LayoutReadError::Conflicting { first: 0, second });
                }
            }
        }
        Ok(edition.descriptor())
    }
}
impl fmt::Debug for SetupLayoutContext<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Context")
            .field("label", &self.label())
            .field("premise_count", &self.premises.len())
            .finish()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RawField<T> {
    Present(T),
    NotDefinedByLayout,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VersionFieldName {
    Ch10Ver,
    RccVer,
}
impl VersionFieldName {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Ch10Ver => "CH10VER",
            Self::RccVer => "RCCVER",
        }
    }
}
/// Values only, not a source proof, interpreted edition or usable join operand.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DecodedSetupFields {
    version: RawField<u8>,
    name: Option<VersionFieldName>,
    srcc: RawField<bool>,
    frmt: RawField<bool>,
    reserved: u32,
}
impl DecodedSetupFields {
    pub(crate) fn version(self) -> RawField<u8> {
        self.version
    }
    pub(crate) fn version_name(self) -> Option<VersionFieldName> {
        self.name
    }
    pub(crate) fn srcc(self) -> RawField<bool> {
        self.srcc
    }
    pub(crate) fn frmt(self) -> RawField<bool> {
        self.frmt
    }
    pub(crate) fn reserved_bits(self) -> u32 {
        self.reserved
    }
}
// Word masks/availability are those of each closed descriptor's cited figure;
// little endian is checked against that same source's byte_order passage.
fn decode(descriptor: &LayoutDescriptor, prefix: [u8; 4]) -> DecodedSetupFields {
    use RawField::{NotDefinedByLayout, Present};
    let word = u32::from_le_bytes(prefix);
    let name = match descriptor.shape {
        Shape::Reserved => None,
        Shape::Ch10NoFrmt | Shape::Ch10Frmt => Some(VersionFieldName::Ch10Ver),
        Shape::RccFrmt => Some(VersionFieldName::RccVer),
    };
    let has_format = matches!(descriptor.shape, Shape::Ch10Frmt | Shape::RccFrmt);
    let defined = if name.is_none() {
        0
    } else if has_format {
        0x3ff
    } else {
        0x1ff
    };
    DecodedSetupFields {
        version: if name.is_some() {
            Present(prefix[0])
        } else {
            NotDefinedByLayout
        },
        name,
        srcc: if name.is_some() {
            Present(word & 0x100 != 0)
        } else {
            NotDefinedByLayout
        },
        frmt: if has_format {
            Present(word & 0x200 != 0)
        } else {
            NotDefinedByLayout
        },
        reserved: word & !defined,
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LayoutReadError {
    Projection(ProjectionError),
    MissingContext,
    Unsupported { position: usize, raw: u32 },
    Conflicting { first: usize, second: usize },
    NotSetup { actual: u8 },
    ContextMismatch,
    InconsistentBinding,
}
/// One actual current raw source plus the exact borrowed interpretation context.
/// Not Clone/Default/from_parts; never mutates or populates R1a's join fields.
pub(crate) struct BoundSetupFields<'r, 'p, 'c> {
    raw: &'r CoreSetupObservation<'p>,
    context: &'c SetupLayoutContext<'c>,
    descriptor: &'static LayoutDescriptor,
    word_span: Span,
    fields: DecodedSetupFields,
}
impl<'r, 'p, 'c> BoundSetupFields<'r, 'p, 'c> {
    pub(crate) fn bind(
        raw: &'r CoreSetupObservation<'p>,
        receiver: CorePacketSource<'_>,
        context: Option<&'c SetupLayoutContext<'c>>,
    ) -> Result<Self, LayoutReadError> {
        raw.validate_receiver(receiver)
            .map_err(LayoutReadError::Projection)?;
        let actual = receiver.packet_facts().data_type();
        if actual != 0x01 {
            return Err(LayoutReadError::NotSetup { actual });
        }
        let observation = raw.observation();
        let prefix = observation
            .raw_csdw
            .ok_or(LayoutReadError::InconsistentBinding)?;
        let start = observation
            .text_span
            .ok_or(LayoutReadError::InconsistentBinding)?
            .start()
            .checked_sub(4)
            .ok_or(LayoutReadError::InconsistentBinding)?;
        let bound = usize::try_from(receiver.packet_facts().packet_length())
            .map_err(|_| LayoutReadError::InconsistentBinding)?;
        let word_span = Span::new(start, 4, bound).ok_or(LayoutReadError::InconsistentBinding)?;
        let context = context.ok_or(LayoutReadError::MissingContext)?;
        let descriptor = context.select()?;
        Ok(Self {
            raw,
            context,
            descriptor,
            word_span,
            fields: decode(descriptor, prefix),
        })
    }
    pub(crate) fn raw(&self) -> &'r CoreSetupObservation<'p> {
        self.raw
    }
    pub(crate) fn context(&self) -> &'c SetupLayoutContext<'c> {
        self.context
    }
    pub(crate) fn descriptor(&self) -> &'static LayoutDescriptor {
        self.descriptor
    }
    pub(crate) fn word_span(&self) -> Span {
        self.word_span
    }
    pub(crate) fn fields(&self) -> DecodedSetupFields {
        self.fields
    }
    pub(crate) fn validate_receiver(
        &self,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<(), LayoutReadError> {
        self.raw
            .validate_receiver(receiver)
            .map_err(LayoutReadError::Projection)?;
        if !std::ptr::eq(self.context, context) {
            return Err(LayoutReadError::ContextMismatch);
        }
        let fresh = BoundSetupFields::bind(self.raw, receiver, Some(context))?;
        if !std::ptr::eq(self.descriptor, fresh.descriptor)
            || self.word_span != fresh.word_span
            || self.fields != fresh.fields
        {
            return Err(LayoutReadError::InconsistentBinding);
        }
        Ok(())
    }
}
impl fmt::Debug for BoundSetupFields<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoundSetupFields")
            .field("premise", &self.context.label())
            .field("edition", &self.descriptor.edition)
            .field("word_span", &self.word_span)
            .field("fields", &self.fields)
            .finish_non_exhaustive()
    }
}
#[cfg(test)]
mod tests;
