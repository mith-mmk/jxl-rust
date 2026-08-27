use crate::error::Error;
use crate::limits::ResourceLimits;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Setting<T> {
    #[default]
    Auto,
    Value(T),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EncodeOptions {
    pub distance: Setting<f32>,
    pub quality: Setting<f32>,
    pub effort: Setting<u32>,
    pub lossless: Setting<bool>,
    pub alpha_distance: Setting<f32>,
    pub group_order: Setting<u32>,
    pub container: Setting<bool>,
    pub compress_boxes: Setting<bool>,
    pub brotli_effort: Setting<u32>,
    pub modular: Setting<bool>,
    pub num_threads: Setting<i32>,
    pub keep_invisible: Setting<bool>,
    /// Enables the documented expert encoder range when provided.
    pub allow_expert_options: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DecodeOptions {
    pub limits: ResourceLimits,
}

impl EncodeOptions {
    /// Validates option combinations without claiming that the codec supports them.
    pub fn validate(&self) -> Result<(), Error> {
        if let (Setting::Value(_), Setting::Value(_)) = (self.distance, self.quality) {
            return Err(Error::InvalidParameter(
                "distance and quality must not be combined",
            ));
        }
        for (value, min, max, name) in [
            (self.distance, 0.0, 25.0, "distance"),
            (self.quality, 0.0, 100.0, "quality"),
            (self.alpha_distance, 0.0, 25.0, "alpha_distance"),
        ] {
            if let Setting::Value(value) = value
                && (!value.is_finite() || !(min..=max).contains(&value))
            {
                return Err(Error::InvalidParameter(name));
            }
        }
        if let Setting::Value(value) = self.effort
            && !(1..=if self.allow_expert_options { 11 } else { 10 }).contains(&value)
        {
            return Err(Error::InvalidParameter("effort"));
        }
        if let Setting::Value(value) = self.group_order
            && value > 1
        {
            return Err(Error::InvalidParameter("group_order"));
        }
        if let Setting::Value(value) = self.brotli_effort
            && value > 11
        {
            return Err(Error::InvalidParameter("brotli_effort"));
        }
        if let Setting::Value(value) = self.num_threads
            && value < -1
        {
            return Err(Error::InvalidParameter("num_threads"));
        }
        Ok(())
    }
}
