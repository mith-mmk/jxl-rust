use crate::error::{Error, UnsupportedRepresentation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SampleStorage {
    U8,
    U16,
    F32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NativePrecision {
    Integer { bits: u8 },
    Float { bits: u8 },
}

impl NativePrecision {
    pub fn validate_for(self, storage: SampleStorage) -> Result<(), Error> {
        let valid = match (storage, self) {
            (SampleStorage::U8, Self::Integer { bits }) => (1..=8).contains(&bits),
            (SampleStorage::U16, Self::Integer { bits }) => (1..=16).contains(&bits),
            (SampleStorage::F32, Self::Float { bits }) => bits == 32,
            _ => false,
        };
        valid.then_some(()).ok_or(Error::UnsupportedRepresentation(
            UnsupportedRepresentation::InvalidNativePrecision,
        ))
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for u8 {}
    impl Sealed for u16 {}
    impl Sealed for f32 {}
}

pub trait Sample: sealed::Sealed + Copy + Send + Sync + 'static {
    const STORAGE: SampleStorage;
    const ZERO: Self;
}

impl Sample for u8 {
    const STORAGE: SampleStorage = SampleStorage::U8;
    const ZERO: Self = 0;
}
impl Sample for u16 {
    const STORAGE: SampleStorage = SampleStorage::U16;
    const ZERO: Self = 0;
}
impl Sample for f32 {
    const STORAGE: SampleStorage = SampleStorage::F32;
    const ZERO: Self = 0.0;
}
