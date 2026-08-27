use crate::error::{Error, ResourceKind, ResourceLimit, SizeOverflow};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    pub input_bytes: Option<usize>,
    pub width: Option<usize>,
    pub height: Option<usize>,
    pub pixels: Option<usize>,
    pub channels: Option<usize>,
    pub frames: Option<usize>,
    pub metadata_bytes: Option<usize>,
    pub icc_bytes: Option<usize>,
    pub frame_decoded_bytes: Option<usize>,
    pub cumulative_emitted_bytes: Option<usize>,
    pub peak_working_bytes: Option<usize>,
}

impl ResourceLimits {
    pub const fn unlimited() -> Self {
        Self {
            input_bytes: None,
            width: None,
            height: None,
            pixels: None,
            channels: None,
            frames: None,
            metadata_bytes: None,
            icc_bytes: None,
            frame_decoded_bytes: None,
            cumulative_emitted_bytes: None,
            peak_working_bytes: None,
        }
    }

    pub fn check(&self, kind: ResourceKind, requested: usize) -> Result<(), Error> {
        let limit = match kind {
            ResourceKind::InputBytes => self.input_bytes,
            ResourceKind::Width => self.width,
            ResourceKind::Height => self.height,
            ResourceKind::Pixels => self.pixels,
            ResourceKind::Channels => self.channels,
            ResourceKind::Frames => self.frames,
            ResourceKind::MetadataBytes => self.metadata_bytes,
            ResourceKind::IccBytes => self.icc_bytes,
            ResourceKind::FrameDecodedBytes => self.frame_decoded_bytes,
            ResourceKind::CumulativeEmittedBytes => self.cumulative_emitted_bytes,
            ResourceKind::PeakWorkingBytes => self.peak_working_bytes,
        };
        if let Some(limit) = limit.filter(|limit| requested > *limit) {
            return Err(Error::ResourceLimit(ResourceLimit {
                kind,
                limit,
                requested,
            }));
        }
        Ok(())
    }

    pub fn check_image(
        &self,
        width: usize,
        height: usize,
        channels: usize,
        element_size: usize,
    ) -> Result<(usize, usize), Error> {
        if width == 0 || height == 0 {
            return Err(Error::InvalidParameter("image dimensions must be non-zero"));
        }
        self.check(ResourceKind::Width, width)?;
        self.check(ResourceKind::Height, height)?;
        self.check(ResourceKind::Channels, channels)?;
        let pixels = width
            .checked_mul(height)
            .ok_or(Error::SizeOverflow(SizeOverflow::Dimensions))?;
        self.check(ResourceKind::Pixels, pixels)?;
        let elements = pixels
            .checked_mul(channels)
            .ok_or(Error::SizeOverflow(SizeOverflow::Allocation))?;
        let bytes = elements
            .checked_mul(element_size)
            .ok_or(Error::SizeOverflow(SizeOverflow::ByteCount))?;
        self.check(ResourceKind::FrameDecodedBytes, bytes)?;
        Ok((pixels, bytes))
    }
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            input_bytes: Some(1 << 30),
            width: Some(16_384),
            height: Some(16_384),
            pixels: Some(268_435_456),
            channels: Some(64),
            frames: Some(16_384),
            metadata_bytes: Some(64 << 20),
            icc_bytes: Some(16 << 20),
            frame_decoded_bytes: Some(1 << 30),
            cumulative_emitted_bytes: Some(usize::try_from(1_u64 << 32).unwrap_or(usize::MAX)),
            peak_working_bytes: Some(1 << 30),
        }
    }
}
