#![deny(unsafe_code)]
#![allow(missing_docs)]
//! Typed storage and API foundation for the future Pure Rust JPEG XL codec.
//!
//! The codec itself is deliberately not present until the ISO/IEC 18181
//! specifications are supplied. Every codec entry point therefore returns
//! [`Error::UnsupportedFeature`] with
//! [`UnsupportedFeature::CodecNotImplemented`].

mod codec;
mod error;
mod image;
mod limits;
mod options;
mod pixel;
mod sequence;

pub use codec::{decode, decode_bytes, encode, encode_bytes, parse_info, reconstruct_jpeg_bytes};
pub use error::{
    Error, ResourceKind, ResourceLimit, SizeOverflow, UnsupportedFeature, UnsupportedRepresentation,
};
pub use image::{
    ColorInformation, ColorModel, DecodedFrame, DecodedImage, ExtraChannelInformation,
    ExtraChannelRole, ImageBuffer, ImageSpec, JxlInformation, OwnedPlane, Plane, PlaneLayout,
    PlaneRef,
};
pub use limits::ResourceLimits;
pub use options::{DecodeOptions, EncodeOptions, Setting};
pub use pixel::{NativePrecision, Sample, SampleStorage};
pub use sequence::JxlSequenceDecoder;
