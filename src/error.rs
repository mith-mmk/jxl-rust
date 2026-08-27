//! Error types shared by the storage and future codec layers.

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnsupportedFeature {
    CodecNotImplemented,
    UnsupportedColorModel,
    UnsupportedSampleType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnsupportedRepresentation {
    IntegerPrecisionCannotBeRepresentedByF32 { bits: u8 },
    SampleTypeMismatch,
    InvalidNativePrecision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResourceKind {
    InputBytes,
    Width,
    Height,
    Pixels,
    Channels,
    Frames,
    MetadataBytes,
    IccBytes,
    FrameDecodedBytes,
    CumulativeEmittedBytes,
    PeakWorkingBytes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimit {
    pub kind: ResourceKind,
    pub limit: usize,
    pub requested: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeOverflow {
    Dimensions,
    Stride,
    Allocation,
    ByteCount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    InvalidParameter(&'static str),
    InvalidPixelLayout(&'static str),
    UnsupportedFeature(UnsupportedFeature),
    UnsupportedRepresentation(UnsupportedRepresentation),
    UnsupportedOption(&'static str),
    ResourceLimit(ResourceLimit),
    SizeOverflow(SizeOverflow),
    AllocationFailed { element_count: usize },
    TruncatedInput,
    InvalidBitstream,
    InvalidState(&'static str),
    Aborted,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidParameter(value) => write!(f, "invalid parameter: {value}"),
            Self::InvalidPixelLayout(value) => write!(f, "invalid pixel layout: {value}"),
            Self::UnsupportedFeature(value) => write!(f, "unsupported feature: {value:?}"),
            Self::UnsupportedRepresentation(value) => {
                write!(f, "unsupported representation: {value:?}")
            }
            Self::UnsupportedOption(value) => write!(f, "unsupported option: {value}"),
            Self::ResourceLimit(value) => write!(f, "resource limit exceeded: {value:?}"),
            Self::SizeOverflow(value) => write!(f, "size overflow: {value:?}"),
            Self::AllocationFailed { element_count } => {
                write!(f, "allocation failed for {element_count} elements")
            }
            Self::TruncatedInput => f.write_str("truncated input"),
            Self::InvalidBitstream => f.write_str("invalid bitstream"),
            Self::InvalidState(value) => write!(f, "invalid state: {value}"),
            Self::Aborted => f.write_str("operation aborted"),
        }
    }
}

impl std::error::Error for Error {}
