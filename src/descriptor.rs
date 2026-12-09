mod pool;
mod set;

use tuhka::vk;

use bytemuck::{Zeroable, ByteEq, ByteHash, NoUninit};

use crate::*;

pub use pool::*;
pub use set::*;

/// Specifies the type of a shader descriptor.
///
/// The default value is [`Sampler`][Self::Sampler].
#[repr(i32)]
#[derive(Default, Clone, Copy, Zeroable, ByteEq, ByteHash, Debug)]
pub enum DescriptorType {
    /// Specifies a sampler descriptor.
    /// # SPIR-V type
    /// `OpTypeSampler`.
    #[default]
    Sampler = 0,
    /// Specifies combined image/sampler descriptor
    /// # SPIR-V type
    /// `OpTypeSampledImage`.
    CombinedImageSampler,
    /// Specifies a sampled image descriptor.
    /// # SPIR-V type
    /// `OpTypeImage` with `sampled = 1`.
    SampledImage,
    /// Specifies a storage image descriptor.
    /// # SPIR-V type
    /// `OpTypeImage` with `sampled = 2`.
    StorageImage,
    /// Specifies a uniform texel buffer descriptor 
    /// # SPIR-V type
    /// `OpTypeImage` with `dim = Buffer` and `sampled = 1`.
    UniformTexelBuffer,
    /// Specifies a storage texel buffer descriptor.
    /// # SPIR-V type
    /// `OpTypeImage` with `dim = Buffer` and `sampled = 2`
    StorageTexelBuffer,
    /// Specifies a uniform buffer descriptor.
    /// # SPIR-V type
    /// Block decorated `OpTypeStruct` in a variable of `Uniform` storage class.
    UniformBuffer,
    /// Specifies a storage buffer descriptor.
    /// # SPIR-V type
    /// Block decorated `OpTypeStruct` in a variable of `StorageBuffer` storage class.
    StorageBuffer,
    /// Specifies an input inline uniform block.
    /// # SPIR-V type
    /// Defined identically as [`UniformBuffer`][Self::UniformBuffer]
    InlineUniformBlock,
}
unsafe impl NoUninit for DescriptorType {}
impl DescriptorType {
    /// The number of variants in this enum.
    pub const VARIANT_COUNT: usize = Self::InlineUniformBlock as usize + 1; 
}
impl From<DescriptorType> for vk::DescriptorType {
    #[inline]
    fn from(value: DescriptorType) -> Self {
        static TYPES: [vk::DescriptorType; DescriptorType::VARIANT_COUNT] = [
            vk::DescriptorType::SAMPLER,
            vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
            vk::DescriptorType::SAMPLED_IMAGE,
            vk::DescriptorType::STORAGE_IMAGE,
            vk::DescriptorType::UNIFORM_TEXEL_BUFFER,
            vk::DescriptorType::STORAGE_TEXEL_BUFFER,
            vk::DescriptorType::UNIFORM_BUFFER,
            vk::DescriptorType::STORAGE_BUFFER,
            vk::DescriptorType::INLINE_UNIFORM_BLOCK,
        ];
        TYPES[value as usize]
    }
}

/// A [`Buffer`] binding.
///
/// # Valid usage
/// - [`offset`] **must** be less than the size of [`buffer`][1].
/// - If [`range`] is `Some`:
///     - [`offset`] + [`range`] **must** be less than or equal to the size of the [`buffer`][1].
///
/// [1]: Self::buffer
/// [`offset`]: Self::offset
/// [`range`]: Self::range
#[derive(Clone, Copy)]
pub struct BufferBinding<'a> {
    /// The [`Buffer`] object.
    pub buffer: &'a Buffer,
    /// An offset to the buffer.
    pub offset: DeviceSize,
    /// The size of the buffer binding, or `None` indicating the rest of the [`Buffer`] from
    /// [`offset`][Self::offset].
    pub range: Option<NonZeroDeviceSize>,
}

/// A combined [`Image`]/[`Sampler`] binding.
#[derive(Clone, Copy)]
pub struct ImageSamplerBinding<'a> {
    /// The [`ImageView`] of this binding.
    pub image_view: &'a ImageView,
    /// The [`Sampler`] of this binding.
    pub sampler: &'a Sampler,
}

/// An inline uniform block binding.
///
/// # Valid usage
/// - The length of [`data`] **must** be a multiple of `4`.
///
/// [`data`]: Self::data
#[derive(Clone, Copy)]
pub struct InlineUniformBlockBinding<'a> {
    /// The data used to update the binding.
    pub data: &'a [u8],
}

/// [`DescriptorBinding`] resources.
#[non_exhaustive]
#[derive(Clone, Copy)]
pub enum BindingResources<'a>
{
    /// Specifies a set of [buffer bindings].
    ///
    /// # Applicable descriptor types
    /// - [`UniformBuffer`]
    /// - [`StorageBuffer`]
    ///
    /// [buffer bindings]: BufferBinding
    /// [`UniformBuffer`]: DescriptorType::UniformBuffer
    /// [`StorageBuffer`]: DescriptorType::StorageBuffer
    Buffer(&'a [BufferBinding<'a>]),
    /// Specifies a set of [image bindings].
    ///
    /// # Applicable descriptor types
    /// - [`SampledImage`]
    /// - [`StorageImage`]
    ///
    /// [image bindings]: ImageView
    /// [`SampledImage`]: DescriptorType::SampledImage
    /// [`StorageImage`]: DescriptorType::StorageImage
    Image(&'a [&'a ImageView]),
    /// Specifies a set of [sampler bindings].
    ///
    /// # Applicable descriptor types
    /// - [`Sampler`]
    ///
    /// [sampler bindings]: Sampler
    /// [`Sampler`]: DescriptorType::Sampler
    Sampler(&'a [&'a Sampler]),
    /// Specifies a set of [combined image/sampler bindings].
    ///
    /// # Applicable descriptor types
    /// - [`CombinedImageSampler`]
    ///
    /// [combined image/sampler bindings]: ImageSamplerBinding
    /// [`CombinedImageSampler`]: DescriptorType::CombinedImageSampler
    ImageSampler(&'a [ImageSamplerBinding<'a>]),
    /* TODO:
    * TexelBuffer(&'a BufferView),
    */
    /// An [inline uniform block] binding.
    ///
    /// # Applicable descriptor types
    /// - [`InlineUniformBlock`]
    ///
    /// [inline uniform block]: InlineUniformBlockBinding
    /// [`InlineUniformBlock`]: DescriptorType::InlineUniformBlock
    InlineUniformBlock(InlineUniformBlockBinding<'a>),
}

/// A descriptor binding.
#[derive(Clone, Copy)]
pub struct DescriptorBinding<'a> {
    /// The binding number.
    pub binding: u32,
    /// The resources of the binding.
    pub resources: BindingResources<'a>,
}
