use crate::error::{Error, UnsupportedFeature};
use crate::image::DecodedFrame;
use crate::options::DecodeOptions;

#[derive(Debug)]
pub struct JxlSequenceDecoder {}

impl JxlSequenceDecoder {
    pub fn new(_data: &[u8], _options: DecodeOptions) -> Result<Self, Error> {
        Err(Error::UnsupportedFeature(
            UnsupportedFeature::CodecNotImplemented,
        ))
    }

    pub fn next_frame(&mut self) -> Result<Option<DecodedFrame>, Error> {
        Err(Error::UnsupportedFeature(
            UnsupportedFeature::CodecNotImplemented,
        ))
    }

    pub fn decode_frame(&mut self, _index: usize) -> Result<DecodedFrame, Error> {
        Err(Error::UnsupportedFeature(
            UnsupportedFeature::CodecNotImplemented,
        ))
    }
}
