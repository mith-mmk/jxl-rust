use crate::error::{Error, UnsupportedFeature};
use crate::image::{DecodedImage, ImageBuffer, JxlInformation};
use crate::options::{DecodeOptions, EncodeOptions};

fn not_implemented() -> Error {
    Error::UnsupportedFeature(UnsupportedFeature::CodecNotImplemented)
}

pub fn decode(_data: &[u8], _options: &DecodeOptions) -> Result<DecodedImage, Error> {
    Err(not_implemented())
}

pub fn decode_bytes(data: &[u8]) -> Result<DecodedImage, Error> {
    decode(data, &DecodeOptions::default())
}

pub fn parse_info(_data: &[u8], _options: &DecodeOptions) -> Result<JxlInformation, Error> {
    Err(not_implemented())
}

pub fn encode(image: &ImageBuffer, options: &EncodeOptions) -> Result<Vec<u8>, Error> {
    let _ = image;
    options.validate()?;
    Err(not_implemented())
}

pub fn encode_bytes(image: &ImageBuffer) -> Result<Vec<u8>, Error> {
    encode(image, &EncodeOptions::default())
}

pub fn reconstruct_jpeg_bytes(_data: &[u8], _options: &DecodeOptions) -> Result<Vec<u8>, Error> {
    Err(not_implemented())
}
