use core::{
    num::NonZeroU32,
    ops::{RangeBounds, Bound},
};

use bytemuck::NoUninit;

use tuhka::vk;

use crate::*;

/// Specifies a range image subresource layers in a specific mip level and [`ImageAspects`].
///
/// The default value specifies all aspects and layers at mip level `0`.
#[repr(C)]
#[derive(Default, Clone, Copy, NoUninit)]
pub struct ImageSubresourceLayers {
    /// Specifies which [image aspects] to include in this range.
    ///
    /// # Valid usage
    /// - The image's [`Format`] **must** include all aspects in the value.
    ///
    /// [image aspects]: ImageAspects
    pub aspects: ImageAspects,
    /// Specifies which mip level the layers target.
    ///
    /// # Valid usage
    /// - This **must** be less than [`Image::mip_levels`].
    pub mip_level: u32,
    /// Specifies the base array layer.
    ///
    /// # Valid usage
    /// - This **must** be less than [`Image::array_layers`].
    pub base_array_layer: u32,
    /// Specifies how many layers are included in this range.
    ///
    /// A `None` value specifies remaining layers from [`base_array_layer`].
    ///
    /// # Valid usage
    /// - If this is `Some`:
    ///     - this + [`base_array_layer`] **must** be less than or equal to [`Image::array_layers`].
    ///
    /// [`base_array_layer`]: Self::base_array_layer
    pub layer_count: Option<NonZeroU32>,
}

impl ImageSubresourceLayers {

    /// Specifies which [image aspects] to include in this range.
    #[inline]
    pub fn aspects(mut self, aspects: ImageAspects) -> Self {
        self.aspects = aspects;
        self
    }

    /// Specifies which mip level the layers target.
    #[inline]
    pub fn mip_level(mut self, mip_level: u32) -> Self {
        self.mip_level = mip_level;
        self
    }

    /// Copies `self` and sets `base_array_layer` and `layer_count` based on a range.
    #[inline]
    pub fn layers(mut self, layers: impl RangeBounds<u32>) -> Self {
        let start = match layers.start_bound()
        {
            Bound::Included(&inc) => inc,
            Bound::Excluded(&ex) => ex,
            Bound::Unbounded => 0,
        };
        let count = match layers.end_bound() {
            Bound::Included(&inc) => NonZeroU32::new(inc + 1 - start),
            Bound::Excluded(&ex) => NonZeroU32::new(ex - start),
            Bound::Unbounded => None,
        };
        self.base_array_layer = start;
        self.layer_count = count;
        self
    }
}

impl From<ImageSubresourceLayers> for vk::ImageSubresourceLayers {
    #[inline]
    fn from(value: ImageSubresourceLayers) -> Self {
        bytemuck::cast(value)
    }
}

/// Specifies an offset into an [`Image`] used in copy commands.
#[derive(Default, Clone, Copy)]
pub struct ImageOffset {
    /// The `x` offset.
    pub x: u32,
    /// The `y` offset.
    pub y: u32,
    /// The `z` offset.
    pub z: u32,
}

/// Defines a buffer texel region used in copy commands.
#[derive(Default, Clone, Copy)]
pub struct BufferTexelRegion {
    /// An offset into the buffer.
    pub offset: DeviceSize,
    /// Specifies row length used in defining a larger image in buffer memory, which controls
    /// addressing calculations.
    ///
    /// If this is zero, that aspect of the buffer memory is considered to be tightly packed
    /// according to `image_extent` defined in the copy command.
    ///
    /// # Valid usage
    /// - If this is not zero, this **must** be greater than equal to the width of `image_extent`.
    pub row_length: u32,
    /// Specifies image height used in defining a larger image in buffer memory, which controls
    /// addressing calculations.
    ///
    /// If this is zero, that aspect of the buffer memory is considered to be tightly packed
    /// according to `image_extent` defined in the copy command.
    ///
    /// # Valid usage
    /// - If this is not zero, this **must** be greater than equal to the height of
    ///   `image_extent`.
    pub image_height: u32,
}

/// Specifies which texel regions to copy from/to a buffer.
#[derive(Clone, Copy)]
pub struct BufferTexelCopy<'a> {
    /// The source or destination buffer.
    pub buffer: &'a Buffer, 
    /// The region, which controls addressing calculations.
    pub region: BufferTexelRegion,
}

/// Specifies an image copy used in copy commands.
#[derive(Clone, Copy)]
pub struct ImageTexelCopy<'a> {
    /// The source or destination image.
    pub image: &'a Image,
    /// The image layers to copy to/from.
    pub subresource: ImageSubresourceLayers,
    /// The initial texel offset into the image.
    pub offset: ImageOffset,
}

impl CommandBufferRecorder<'_> {

    /// Updates the contents of a buffer up to `65536` bytes.
    ///
    /// # Valid usage
    /// - `dst` **must** have been created with the [`TRANSFER_DST`] usage.
    /// - `dst_offset` **must** be less than the size of `dst`.
    /// - `dst_offset + data.len()` **must** be less than or equal to the size of `dst`.
    /// - `dst_offset` **must** be a multiple of `4`.
    /// - `data.len()` **must** be less than or equal to `65536` and it **must** be a multiple of
    ///   `4`.
    ///
    /// [`TRANSFER_DST`]: BufferUsages::TRANSFER_DST
    pub fn update_buffer(
        &mut self,
        dst: &Buffer,
        dst_offset: DeviceSize,
        data: &[u8],
    ) -> Result<(), Error> {
        if !dst.usage().contains(BufferUsages::TRANSFER_DST) {
            Err(err!(
                "`dst` doesn't have the `TRANSFER_DST` usage"
            ))?
        }
        if dst_offset >= dst.size() {
            Err(err!(
                "`dst_offset` is greater than or equal to `dst.size()`",
            ))?
        }
        if dst_offset + data.len() as u64 > dst.size() {
            Err(err!(
                "`dst_offset + data.len()` is greater than `dst.size()`",
            ))?
        }
        if !dst_offset.is_multiple_of(4) {
            Err(err!(
                "`dst_offset` is not a multiple of `4`",
            ))?
        }
        if data.len() > 65536 {
            Err(err!(
                "`data.len()` is greater than `65536`",
            ))?
        }
        if data.len().is_multiple_of(4) {
            Err(err!(
                "`data.len()` is not a multiple of `4`",
            ))?
        }
        let queue_family_index = self
            .command_buffer
            .pool().queue().family_index();
        let cache = self.command_buffer.state_cache
            .as_mut()
            .unwrap();
        cache.insert_buffer(
            dst.clone(),
            BufferState {
                queue_family_index,
                stage: vk::PipelineStageFlags2::COPY,
                access: vk::AccessFlags2::TRANSFER_WRITE,
            });
        unsafe {
            self.command_buffer
                .device()
                .functions()
                .cmd_update_buffer(
                    self.command_buffer.handle(),
                    dst.handle(),
                    dst_offset,
                    data,
                );
        }
        Ok(())
    }

    /// Copies regions of buffer memory to regions of buffer memory.
    ///
    /// # Valid usage
    /// - `src` **must** have the [`TRANSFER_SRC`] usage.
    /// - `dst` **must** have the [`TRANSFER_DST`] usage.
    /// - `src_offset` **must** be less than `src.size()`, and
    /// - `dst_offset` **must** be less than `dst.size()`, and
    /// - `src_offset + size` **must** be less than or equal to `src.size()`, and
    /// - `dst_offset + size` **must** be less than or equal to `dst.size()`, and
    /// - if the source and destination buffers are equal:
    ///     - `src_offset..src_offset + size` **must** not overlap with
    ///       `dst_offset..dst_offset + size`.
    ///
    /// [`TRANSFER_SRC`]: BufferUsages::TRANSFER_SRC
    /// [`TRANSFER_DST`]: BufferUsages::TRANSFER_DST
    pub fn copy_buffer(
        &mut self,
        src: &Buffer,
        dst: &Buffer,
        src_offset: DeviceSize,
        dst_offset: DeviceSize,
        size: NonZeroDeviceSize,
    ) -> Result<(), Error> {
        if !src.usage()
            .contains(BufferUsages::TRANSFER_SRC)
        {
            Err(err!(
                "`src` doesn't have the `TRANSFER_SRC` usage"
            ))?
        }
        if !dst.usage()
            .contains(BufferUsages::TRANSFER_DST)
        {
            Err(err!(
                "`dst` doesn't have the `TRANSFER_DST` usage"
            ))?
        }
        let queue_family_index = self
            .command_buffer
            .pool().queue().family_index();
        let cache = self.command_buffer.state_cache
            .as_mut()
            .unwrap();
        cache.insert_buffer(
            src.clone(),
            BufferState {
                queue_family_index,
                stage: vk::PipelineStageFlags2::COPY,
                access: vk::AccessFlags2::TRANSFER_READ,
            });
        cache.insert_buffer(
            dst.clone(),
            BufferState {
                queue_family_index,
                stage: vk::PipelineStageFlags2::COPY,
                access: vk::AccessFlags2::TRANSFER_WRITE,
            });
        if src.id() == dst.id()
            && src_offset < dst_offset + size.get()
            && dst_offset < src_offset + size.get()
        {
            Err(err!(
                "source and destination memory ranges overlap"
            ))?
        }
        let src_size = src.size();
        let dst_size = dst.size();
        if src_offset >= src_size {
            Err(err!(
                "`src_offset` is greater than or equal to `src.size()`"
            ))?
        }
        if dst_offset >= dst_size {
            Err(err!(
                "`dst_offset` is greater than or equal to `dst.size()`"
            ))?
        }
        if src_offset + size.get() > src_size {
            Err(err!(
                "`src_offset + size` is greater than `src.size()`"
            ))?
        }
        if dst_offset + size.get() > dst_size {
            Err(err!(
                "`dst_offset + size` is greater than `dst.size()`"
            ))?
        }
        let copy = vk::BufferCopy2 {
            src_offset,
            dst_offset,
            size: size.get(),
            ..Default::default()
        };
        unsafe {
            self.command_buffer
                .device()
                .functions()
                .cmd_copy_buffer2(
                    self.command_buffer.handle(),
                    &vk::CopyBufferInfo2::default()
                        .src_buffer(src.handle())
                        .dst_buffer(dst.handle())
                        .regions(&[copy])
                );
        }
        Ok(())
    }

    /// Copies regions of buffer memory to regions of image memory.
    ///
    /// # Valid usage
    /// - [`buffer`] **must** have the [`TRANSFER_SRC`] buffer usage.
    /// - [`image`] **must** have the [`TRANSFER_DST`] image usage.
    /// - `src.region.offset` **must** be a multiple of 4, and
    /// - the copy **must** fit in the buffer as [as described in the Vulkan docs], and
    /// - `dst.offset + copy_extent` **must** be less than the extent of `image`, and
    /// - `dst.subresource.aspects` **must** be a valid combination of [`ImageAspects`] bits
    ///   for the format of [`image`], and
    /// - the number of set bits in `dst.subresource.aspects` **must** be `1`, and
    /// - the `dst.offset.x` **must** be a multiple of [`texel_block_extent`] width of the
    ///   format of [`image`], and
    /// - the `dst.offset.y` **must** be a multiple of [`texel_block_extent`] height, and
    /// - the `dst.offset.z` **must** be a multiple of [`texel_block_extent`] depth, and
    /// - if `dst.offset.x + copy_extent.width` is not equal to the width of the image:   
    ///     - `copy_extent.width` **must** be a multiple of [`texel_block_extent`] width, and
    /// - if `dst.offset.y + copy_extent.height` is not equal to the height of the image:   
    ///     - `copy_extent.height` **must** be a multiple of [`texel_block_extent`] height, and
    /// - if `dst.offset.z + copy_extent.depth` is not equal to the depth of the image:   
    ///     - `copy_extent.depth` **must** be a multiple of [`texel_block_extent`] depth.
    ///
    /// [`buffer`]: BufferTexelCopy::buffer
    /// [`image`]: ImageTexelCopy::image
    /// [as described in the Vulkan docs]: https://docs.vulkan.org/spec/latest/chapters/copies.html#copies-buffers-images-addressing
    /// [`TRANSFER_SRC`]: BufferUsages::TRANSFER_SRC
    /// [`TRANSFER_DST`]: ImageUsages::TRANSFER_DST
    /// [`texel_block_extent`]: FormatCompatibility::texel_block_extent
    pub fn copy_buffer_to_image(
        &mut self,
        src: BufferTexelCopy<'_>,
        mut dst: ImageTexelCopy<'_>,
        copy_extent: ImageExtent,
    ) -> Result<(), Error> {
        if !src.buffer
            .usage()
            .contains(BufferUsages::TRANSFER_SRC)
        {
            Err(err!(
                "`src.buffer` doesn't have the `TRANSFER_SRC` usage"
            ))?
        }
        if !dst.image
            .usage()
            .contains(ImageUsages::TRANSFER_DST)
        {
            Err(err!(
                "`dst.image` doesn't have the `TRANSFER_DST` usage"
            ))?
        }
        if dst.image.samples() != SampleCountBit::X1 {
            Err(err!(
                "`dst.image.samples()` is not `X1`",
            ))?
        }
        let queue_family_index = self.command_buffer
            .pool().queue().family_index();
        let mut cache = self.command_buffer.state_cache
            .take()
            .unwrap();
        cache.insert_buffer(
            src.buffer.clone(),
            BufferState {
                queue_family_index,
                stage: vk::PipelineStageFlags2::COPY,
                access: vk::AccessFlags2::TRANSFER_READ,
            }
        );
        let format = dst.image.format();
        let is_color = format.numeric_format_color().is_some();
        let compat = format.compatibility();
        let block_size = compat.texel_block_size() as DeviceSize;
        let block_extent: [u32; 3] = compat.texel_block_extent();
        let [block_width, block_height, block_depth] = block_extent
            .map(|d| d as DeviceSize);
        let image_layers = dst.image.array_layers();
        let image_levels = dst.image.mip_levels();
        let image_extent = dst.image.extent();
        let aspects = dst.image.format().aspects();
        let buffer_size = src.buffer.size();
        if is_color
            && !src.region.offset.is_multiple_of(4)
        {
            Err(err!(
                "`src.region.offset` is not a multiple of `4`",
            ))?
        }
        if dst.subresource.mip_level >= image_levels {
            Err(err!(
                "`dst.subresource.mip_level` `{}` is greater than or equal to `dst.image` mip levels `{}`",
                dst.subresource.mip_level, image_levels,
            ))?
        }
        let image_extent = image_extent.lod(dst.subresource.mip_level);
        if !dst.offset.x.is_multiple_of(block_width as u32) {
            Err(err!(
                "`dst.offset.x` is not a multiple of texel block width `{block_width}`"
            ))?
        }
        if !dst.offset.y.is_multiple_of(block_height as u32) {
            Err(err!(
                "`dst.offset.y` is not a multiple of texel block height `{block_height}`"
            ))?
        }
        if !dst.offset.z.is_multiple_of(block_depth as u32) {
            Err(err!(
                "`dst.offset.z` is not a multiple of texel block height `{block_depth}`"
            ))?
        }
        if !src.region.row_length.is_multiple_of(block_width as u32) {
            Err(err!(
                "`src.region.row_length` is not a multiple of texel block width `{block_width}"
            ))?
        }
        if !src.region.image_height.is_multiple_of(block_height as u32) {
            Err(err!(
                "`src.region.image_height` is not a multiple of texel block height `{block_height}"
            ))?
        }
        if !copy_extent.width.is_multiple_of(block_width as u32)
            && dst.offset.x + copy_extent.width != image_extent.width
        {
            Err(err!(
                "`copy_extent.width` is not a multiple of texel block height `{block_depth}`"
            ))?
        }
        if !copy_extent.height.is_multiple_of(block_height as u32)
            && dst.offset.y + copy_extent.height != image_extent.height
        {
            Err(err!(
                "`copy_extent.height` is not a multiple of texel block height `{block_depth}`"
            ))?
        }
        if !copy_extent.depth.is_multiple_of(block_depth as u32)
            && dst.offset.z + copy_extent.depth != image_extent.depth
        {
            Err(err!(
                "`copy_extent.depth` is not a multiple of texel block depth `{block_depth}`"
            ))?
        }
        if dst.subresource.aspects.bits().count_ones() != 1 {
            Err(err!(
                "`dst.subresource` aspect mask has more or less than `1` bit set",
            ))?
        }
        if !aspects.contains(dst.subresource.aspects) {
            Err(err!(
                "`dst.image` doesnt contain aspect `{}`",
                dst.subresource.aspects,
            ))?
        }
        if dst.subresource.base_array_layer >= image_layers {
            Err(err!(
                "`dst.subresource.base_array_layer` is greater than or equal to image layer count `{image_layers}`",
            ))?
        }
        let layer_count =
            if let Some(count) = dst.subresource.layer_count {
                let count = count.get();
                if dst.subresource.base_array_layer + count > image_layers {
                    Err(err!(
                        "`dst.subresource.base_array_layer + dst.subresource.layer_count` is greater than image layer count `{image_layers}`",
                    ))?
                }
                count
            } else {
                image_layers - dst.subresource.base_array_layer
            } as DeviceSize;
        if copy_extent.is_zero() {
            Err(err!(
                "`copy_extent` is zero"
            ))?
        }
        let width = copy_extent.width as DeviceSize;
        let height = copy_extent.height as DeviceSize;
        let depth = copy_extent.depth as DeviceSize;
        if dst.offset.x + width as u32 >  image_extent.width {
            Err(err!(
                "`dst.offset.x + copy_extent.width` is greater than `dst.image` extent width `{}`",
                image_extent.width,
            ))?
        }
        if dst.offset.y + height as u32 > image_extent.height {
            Err(err!(
                "`dst.offset.y + copy_extent.height` is greater than `dst.image` extent height `{}`",
                image_extent.height,
            ))?
        }
        if dst.offset.z + depth as u32 > image_extent.depth {
            Err(err!(
                "`dst.offset.z + copy_extent.depth` is greater than `dst.image` extent depth `{}`",
                image_extent.depth,
            ))?
        }
        if src.region.row_length != 0
            && src.region.row_length < width as u32
        {
            Err(err!(
                "`src.region.row_length` is not zero, but it is less than `copy_extent.width` `{width}`",
            ))?
        }
        if src.region.image_height != 0
            && src.region.image_height < height as u32
        {
            Err(err!(
                "`src.region.image_height` is not zero, but it is less than `copy_extent.height` `{height}`",
            ))?
        }
        let last_layer = dst.subresource.base_array_layer as DeviceSize + layer_count - 1;
        let row_extent = (src.region.row_length as DeviceSize).max(width).div_ceil(block_width) * block_size;
        let slice_extent = (src.region.image_height as DeviceSize).max(height).div_ceil(block_height) * row_extent;
        let layer_extent = depth.div_ceil(block_depth) * slice_extent;
        let last_buf_x = copy_extent.width as DeviceSize - 1;
        let last_buf_y = copy_extent.height as DeviceSize - 1;
        let last_buf_z = copy_extent.depth as DeviceSize - 1;
        let last_address = src.region.offset
            + last_buf_x / block_width * block_size
            + last_buf_y / block_height * row_extent
            + last_buf_z / block_depth * slice_extent
            + last_layer * layer_extent;
        if last_address > buffer_size {
            Err(err!(
                "the greatest calculated buffer address `{}` is greater than the size of `src.buffer` `{}`",
                last_address, buffer_size,
            ))?
        }
        dst.subresource.layer_count = NonZeroU32::new(layer_count as u32);
        let copy = vk::BufferImageCopy2 {
            buffer_offset: src.region.offset,
            buffer_row_length: src.region.row_length,
            buffer_image_height: src.region.image_height,
            image_subresource: dst.subresource.into(),
            image_offset: vk::Offset3D {
                x: dst.offset.x as i32,
                y: dst.offset.y as i32,
                z: dst.offset.z as i32,
            },
            image_extent: copy_extent.into(),
            ..Default::default()
        };
        unsafe {
            cache.insert_image(
                dst.image.clone(),
                ImageState {
                    stage: vk::PipelineStageFlags2::COPY,
                    access: vk::AccessFlags2::TRANSFER_WRITE,
                    queue_family_index,
                    layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                },
                vk::ImageSubresourceRange {
                    aspect_mask: dst.subresource.aspects.into(),
                    base_mip_level: dst.subresource.mip_level,
                    level_count: 1,
                    base_array_layer: dst.subresource.base_array_layer,
                    layer_count: layer_count as u32,
                },
                &self.command_buffer.tmp_alloc,
            );
            self.command_buffer
                .device()
                .functions()
                .cmd_copy_buffer_to_image2(
                    self.command_buffer.handle(),
                    &vk::CopyBufferToImageInfo2::default()
                        .src_buffer(src.buffer.handle())
                        .dst_image(dst.image.handle())
                        .dst_image_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                        .regions(&[copy])
                );
        }
        self.command_buffer.state_cache = Some(cache);
        Ok(())
    }
}
