use core::num::NonZeroU64;

/// The size type of GPU buffer ranges.
///
/// May differ from [`usize`] on platforms that are not 64-bit.
pub type DeviceSize = u64;
/// Non-zero [`DeviceSize`].
pub type NonZeroDeviceSize = NonZeroU64;

/// A [`Device`][crate::Device] address type, which **can** be used in a shader to access a buffer's memory 
/// through a `PhysicalStorageBuffer` storage class pointer.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ShaderDeviceAddress(pub(crate) u64);
