use crate::error::{Error, SizeOverflow};
use crate::limits::ResourceLimits;
use crate::pixel::{NativePrecision, Sample, SampleStorage};
use core::mem::size_of;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorModel {
    Gray,
    Rgb,
    Cmyk,
}

impl ColorModel {
    pub const fn channels(self) -> usize {
        match self {
            Self::Gray => 1,
            Self::Rgb => 3,
            Self::Cmyk => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtraChannelRole {
    Alpha,
    SpotColor,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraChannelInformation {
    pub role: ExtraChannelRole,
    pub associated_color_channel_indices: Vec<usize>,
    pub premultiplied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ColorInformation {
    #[default]
    Unspecified,
    IccProfile(Vec<u8>),
    Cicp([u8; 4]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaneLayout {
    pub offset: usize,
    pub row_stride: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plane<T: Sample> {
    width: usize,
    height: usize,
    layout: PlaneLayout,
    samples: Vec<T>,
}

fn validate_plane_bounds(
    width: usize,
    height: usize,
    layout: PlaneLayout,
    sample_len: usize,
) -> Result<(), Error> {
    if width == 0 || height == 0 {
        return Err(Error::InvalidParameter("plane dimensions must be non-zero"));
    }
    if layout.row_stride < width {
        return Err(Error::InvalidPixelLayout(
            "row stride is smaller than row width",
        ));
    }
    let row_offset = (height - 1)
        .checked_mul(layout.row_stride)
        .ok_or(Error::SizeOverflow(SizeOverflow::Stride))?;
    let end = layout
        .offset
        .checked_add(row_offset)
        .and_then(|value| value.checked_add(width))
        .ok_or(Error::SizeOverflow(SizeOverflow::Allocation))?;
    if end > sample_len {
        return Err(Error::InvalidPixelLayout(
            "plane slice does not cover the last row",
        ));
    }
    Ok(())
}

/// A checked borrowed view over a plane with a sample-unit stride.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneRef<'a, T: Sample> {
    width: usize,
    height: usize,
    layout: PlaneLayout,
    samples: &'a [T],
}

impl<'a, T: Sample> PlaneRef<'a, T> {
    pub fn from_slice(
        width: usize,
        height: usize,
        layout: PlaneLayout,
        samples: &'a [T],
    ) -> Result<Self, Error> {
        validate_plane_bounds(width, height, layout, samples.len())?;
        Ok(Self {
            width,
            height,
            layout,
            samples,
        })
    }

    pub const fn width(&self) -> usize {
        self.width
    }
    pub const fn height(&self) -> usize {
        self.height
    }
    pub const fn layout(&self) -> PlaneLayout {
        self.layout
    }
    pub fn samples(&self) -> &'a [T] {
        self.samples
    }
}

impl<T: Sample> Plane<T> {
    pub fn new(width: usize, height: usize, limits: &ResourceLimits) -> Result<Self, Error> {
        Self::with_stride(width, height, width, limits)
    }

    pub fn with_stride(
        width: usize,
        height: usize,
        row_stride: usize,
        limits: &ResourceLimits,
    ) -> Result<Self, Error> {
        if width == 0 || height == 0 {
            return Err(Error::InvalidParameter("plane dimensions must be non-zero"));
        }
        if row_stride < width {
            return Err(Error::InvalidPixelLayout(
                "row stride is smaller than row width",
            ));
        }
        let element_count = row_stride
            .checked_mul(height)
            .ok_or(Error::SizeOverflow(SizeOverflow::Stride))?;
        let byte_count = element_count
            .checked_mul(size_of::<T>())
            .ok_or(Error::SizeOverflow(SizeOverflow::ByteCount))?;
        let pixels = width
            .checked_mul(height)
            .ok_or(Error::SizeOverflow(SizeOverflow::Dimensions))?;
        limits.check(crate::error::ResourceKind::Width, width)?;
        limits.check(crate::error::ResourceKind::Height, height)?;
        limits.check(crate::error::ResourceKind::Pixels, pixels)?;
        limits.check(crate::error::ResourceKind::FrameDecodedBytes, byte_count)?;
        limits.check(crate::error::ResourceKind::PeakWorkingBytes, byte_count)?;
        let mut samples = Vec::new();
        samples
            .try_reserve_exact(element_count)
            .map_err(|_| Error::AllocationFailed { element_count })?;
        samples.resize(element_count, T::ZERO);
        Ok(Self {
            width,
            height,
            layout: PlaneLayout {
                offset: 0,
                row_stride,
            },
            samples,
        })
    }

    pub fn from_samples(
        width: usize,
        height: usize,
        layout: PlaneLayout,
        samples: Vec<T>,
        limits: &ResourceLimits,
    ) -> Result<Self, Error> {
        validate_plane_bounds(width, height, layout, samples.len())?;
        let bytes = samples
            .len()
            .checked_mul(size_of::<T>())
            .ok_or(Error::SizeOverflow(SizeOverflow::ByteCount))?;
        let pixels = width
            .checked_mul(height)
            .ok_or(Error::SizeOverflow(SizeOverflow::Dimensions))?;
        limits.check(crate::error::ResourceKind::Width, width)?;
        limits.check(crate::error::ResourceKind::Height, height)?;
        limits.check(crate::error::ResourceKind::Pixels, pixels)?;
        limits.check(crate::error::ResourceKind::FrameDecodedBytes, bytes)?;
        limits.check(crate::error::ResourceKind::PeakWorkingBytes, bytes)?;
        Ok(Self {
            width,
            height,
            layout,
            samples,
        })
    }

    pub const fn width(&self) -> usize {
        self.width
    }
    pub const fn height(&self) -> usize {
        self.height
    }
    pub const fn layout(&self) -> PlaneLayout {
        self.layout
    }
    pub fn samples(&self) -> &[T] {
        &self.samples
    }
    pub const fn storage() -> SampleStorage {
        T::STORAGE
    }
}

/// A per-plane sample storage that permits mixed precision in one image.
#[derive(Debug, Clone, PartialEq)]
pub enum OwnedPlane {
    U8 {
        plane: Plane<u8>,
        precision: NativePrecision,
    },
    U16 {
        plane: Plane<u16>,
        precision: NativePrecision,
    },
    F32 {
        plane: Plane<f32>,
        precision: NativePrecision,
    },
}

impl OwnedPlane {
    pub fn u8(plane: Plane<u8>, precision: NativePrecision) -> Result<Self, Error> {
        precision.validate_for(SampleStorage::U8)?;
        Ok(Self::U8 { plane, precision })
    }
    pub fn u16(plane: Plane<u16>, precision: NativePrecision) -> Result<Self, Error> {
        precision.validate_for(SampleStorage::U16)?;
        Ok(Self::U16 { plane, precision })
    }
    pub fn f32(plane: Plane<f32>, precision: NativePrecision) -> Result<Self, Error> {
        precision.validate_for(SampleStorage::F32)?;
        Ok(Self::F32 { plane, precision })
    }
    fn validate(&self, extra: Option<&ExtraChannelInformation>) -> Result<(), Error> {
        let role_is_alpha = extra.is_some_and(|info| info.role == ExtraChannelRole::Alpha);
        match self {
            Self::U8 { plane, precision } => {
                precision.validate_for(SampleStorage::U8)?;
                let bits = match precision {
                    NativePrecision::Integer { bits } => *bits,
                    _ => 0,
                };
                let max = ((1u16 << bits) - 1) as u8;
                for row in 0..plane.height {
                    for value in &plane.samples[plane.layout.offset + row * plane.layout.row_stride
                        ..plane.layout.offset + row * plane.layout.row_stride + plane.width]
                    {
                        if *value > max {
                            return Err(Error::UnsupportedRepresentation(
                                crate::error::UnsupportedRepresentation::SampleTypeMismatch,
                            ));
                        }
                    }
                }
            }
            Self::U16 { plane, precision } => {
                precision.validate_for(SampleStorage::U16)?;
                let bits = match precision {
                    NativePrecision::Integer { bits } => *bits,
                    _ => 0,
                };
                let max = if bits == 16 {
                    u16::MAX
                } else {
                    ((1u32 << bits) - 1) as u16
                };
                for row in 0..plane.height {
                    for value in &plane.samples[plane.layout.offset + row * plane.layout.row_stride
                        ..plane.layout.offset + row * plane.layout.row_stride + plane.width]
                    {
                        if *value > max {
                            return Err(Error::UnsupportedRepresentation(
                                crate::error::UnsupportedRepresentation::SampleTypeMismatch,
                            ));
                        }
                    }
                }
            }
            Self::F32 { plane, precision } => {
                precision.validate_for(SampleStorage::F32)?;
                for row in 0..plane.height {
                    for value in &plane.samples[plane.layout.offset + row * plane.layout.row_stride
                        ..plane.layout.offset + row * plane.layout.row_stride + plane.width]
                    {
                        if !value.is_finite() || (role_is_alpha && !(0.0..=1.0).contains(value)) {
                            return Err(Error::UnsupportedRepresentation(
                                crate::error::UnsupportedRepresentation::SampleTypeMismatch,
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub const fn width(&self) -> usize {
        match self {
            Self::U8 { plane, .. } => plane.width,
            Self::U16 { plane, .. } => plane.width,
            Self::F32 { plane, .. } => plane.width,
        }
    }
    pub const fn height(&self) -> usize {
        match self {
            Self::U8 { plane, .. } => plane.height,
            Self::U16 { plane, .. } => plane.height,
            Self::F32 { plane, .. } => plane.height,
        }
    }
    pub const fn storage(&self) -> SampleStorage {
        match self {
            Self::U8 { .. } => SampleStorage::U8,
            Self::U16 { .. } => SampleStorage::U16,
            Self::F32 { .. } => SampleStorage::F32,
        }
    }
    pub const fn precision(&self) -> NativePrecision {
        match self {
            Self::U8 { precision, .. } => *precision,
            Self::U16 { precision, .. } => *precision,
            Self::F32 { precision, .. } => *precision,
        }
    }
    pub fn byte_len(&self) -> Result<usize, Error> {
        match self {
            Self::U8 { plane, .. } => Ok(plane.samples.len()),
            Self::U16 { plane, .. } => plane
                .samples
                .len()
                .checked_mul(size_of::<u16>())
                .ok_or(Error::SizeOverflow(SizeOverflow::ByteCount)),
            Self::F32 { plane, .. } => plane
                .samples
                .len()
                .checked_mul(size_of::<f32>())
                .ok_or(Error::SizeOverflow(SizeOverflow::ByteCount)),
        }
    }
}

/// Image description for heterogeneous per-plane storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageSpec {
    pub width: usize,
    pub height: usize,
    pub color_model: ColorModel,
    pub extra_channels: Vec<ExtraChannelInformation>,
    pub color: ColorInformation,
    pub limits: ResourceLimits,
}

/// Owned image storage in which each plane retains its exact sample type.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageBuffer {
    width: usize,
    height: usize,
    color_model: ColorModel,
    planes: Vec<OwnedPlane>,
    extra_channels: Vec<ExtraChannelInformation>,
    color: ColorInformation,
}

impl ImageBuffer {
    pub fn from_planes(spec: ImageSpec, planes: Vec<OwnedPlane>) -> Result<Self, Error> {
        let channels = spec
            .color_model
            .channels()
            .checked_add(spec.extra_channels.len())
            .ok_or(Error::SizeOverflow(SizeOverflow::Allocation))?;
        if planes.len() != channels {
            return Err(Error::InvalidPixelLayout(
                "plane count does not match channel count",
            ));
        }
        if spec.width == 0 || spec.height == 0 {
            return Err(Error::InvalidParameter("image dimensions must be non-zero"));
        }
        spec.limits
            .check(crate::error::ResourceKind::Width, spec.width)?;
        spec.limits
            .check(crate::error::ResourceKind::Height, spec.height)?;
        spec.limits
            .check(crate::error::ResourceKind::Channels, channels)?;
        let canvas_pixels = spec
            .width
            .checked_mul(spec.height)
            .ok_or(Error::SizeOverflow(SizeOverflow::Dimensions))?;
        spec.limits
            .check(crate::error::ResourceKind::Pixels, canvas_pixels)?;
        let bytes = planes.iter().try_fold(0usize, |total, plane| {
            total
                .checked_add(plane.byte_len()?)
                .ok_or(Error::SizeOverflow(SizeOverflow::ByteCount))
        })?;
        spec.limits
            .check(crate::error::ResourceKind::FrameDecodedBytes, bytes)?;
        spec.limits
            .check(crate::error::ResourceKind::PeakWorkingBytes, bytes)?;
        let color_metadata_bytes = match &spec.color {
            ColorInformation::IccProfile(profile) => {
                spec.limits
                    .check(crate::error::ResourceKind::IccBytes, profile.len())?;
                spec.limits
                    .check(crate::error::ResourceKind::MetadataBytes, profile.len())?;
                profile.len()
            }
            ColorInformation::Unspecified | ColorInformation::Cicp(_) => 0,
        };
        let working_bytes = bytes
            .checked_add(color_metadata_bytes)
            .ok_or(Error::SizeOverflow(SizeOverflow::ByteCount))?;
        spec.limits
            .check(crate::error::ResourceKind::PeakWorkingBytes, working_bytes)?;
        for (index, plane) in planes.iter().enumerate() {
            let extra = index
                .checked_sub(spec.color_model.channels())
                .and_then(|index| spec.extra_channels.get(index));
            plane.validate(extra)?;
            if index < spec.color_model.channels()
                && (plane.width() != spec.width || plane.height() != spec.height)
            {
                return Err(Error::InvalidPixelLayout(
                    "core planes must share canvas dimensions",
                ));
            }
            if let Some(info) = extra {
                let mut seen = vec![false; spec.color_model.channels()];
                for &channel in &info.associated_color_channel_indices {
                    if channel >= seen.len() || seen[channel] {
                        return Err(Error::InvalidPixelLayout(
                            "extra channel association is invalid",
                        ));
                    }
                    seen[channel] = true;
                }
            }
        }
        Ok(Self {
            width: spec.width,
            height: spec.height,
            color_model: spec.color_model,
            planes,
            extra_channels: spec.extra_channels,
            color: spec.color,
        })
    }
    pub const fn width(&self) -> usize {
        self.width
    }
    pub const fn height(&self) -> usize {
        self.height
    }
    pub const fn color_model(&self) -> ColorModel {
        self.color_model
    }
    pub fn planes(&self) -> &[OwnedPlane] {
        &self.planes
    }
    pub fn extra_channels(&self) -> &[ExtraChannelInformation] {
        &self.extra_channels
    }
    pub fn color_information(&self) -> &ColorInformation {
        &self.color
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DecodedImage {
    Image(ImageBuffer),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecodedFrame {
    pub image: DecodedImage,
    pub index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct JxlInformation {
    pub width: usize,
    pub height: usize,
    pub frame_count: Option<usize>,
}
