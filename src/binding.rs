use crate::*;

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
#[derive(Clone, Copy)]
pub struct InlineUniformBlockBinding<'a> {
    /// The data used to update the binding.
    pub data: &'a [u8],
}

/// Shader resource bindings.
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
    /// - [`StorageImage``]
    ///
    /// [image bindings]: ImageView
    /// [`SampledImage`]: DescriptorType::SampledImage
    /// [`StorageImage``]: DescriptorType::StorageImage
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
