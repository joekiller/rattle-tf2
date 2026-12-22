#[cfg(not(feature = "b32"))]
/// The integer type used for currencies.
pub type Currency = i64;

#[cfg(feature = "b32")]
/// The integer type used for currencies.
pub type Currency = i32;

/// The bits of a [`Currency`]. Only the contracts use this, so that they hold for either type.
#[allow(dead_code)]
#[cfg(not(feature = "b32"))]
pub const BITS: usize = 64;

/// The bits of a [`Currency`]. Only the contracts use this, so that they hold for either type.
#[allow(dead_code)]
#[cfg(feature = "b32")]
pub const BITS: usize = 32;
