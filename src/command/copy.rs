use core::{
    num::NonZeroU32,
    ops::{RangeBounds, Bound},
};

use bytemuck::NoUninit;

use tuhka::vk;

use crate::*;

use mem::alloc_vec::FixedVec32;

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

/// Specifies a single buffer-image copy region used in [`copy_buffer_to_image`].
///
/// [`copy_buffer_to_image`]: CommandBufferRecorder::copy_buffer_to_image
#[derive(Default, Clone, Copy)]
pub struct BufferImageCopy {
    /// An offset into the buffer.
    pub buffer_offset: DeviceSize,
    /// Specifies row length used in defining a larger image in buffer memory, which controls
    /// addressing calculations.
    ///
    /// If this is zero, that aspect of the buffer memory is considered to be tightly packed
    /// according to [`image_extent`].
    ///
    /// # Valid usage
    /// - If this is not zero, this **must** be greater than equal to the width of [`image_extent`].
    ///
    /// [`image_extent`]: Self::image_extent
    pub buffer_row_length: u32,
    /// Specifies image height used in defining a larger image in buffer memory, which controls
    /// addressing calculations.
    ///
    /// If this is zero, that aspect of the buffer memory is considered to be tightly packed
    /// according to [`image_extent`].
    ///
    /// # Valid usage
    /// - If this is not zero, this **must** be greater than equal to the height of
    ///   [`image_extent`].
    ///
    /// [`image_extent`]: Self::image_extent
    pub buffer_image_height: u32,
    /// Specifies which image layers to copy to.
    pub image_subresource: ImageSubresourceLayers,
    /// Selects the initial offsets in texels of the sub-region of the source or destination
    /// image data.
    pub image_offset: ImageOffset,
    /// The size in texels of the image to copy.
    pub image_extent: ImageExtent,
}
/// Specifies a single buffer-buffer copy region used in [`copy_buffer`].
///
/// [`copy_buffer`]: CommandBufferRecorder::copy_buffer
#[derive(Clone, Copy)]
pub struct BufferCopy {
    /// The offset into the `src` buffer.
    pub src_offset: DeviceSize,
    /// The offset into the `dst` buffer.
    pub dst_offset: DeviceSize,
    /// The size of the region.
    pub size: NonZeroDeviceSize,
}

impl CommandBufferRecorder<'_> {

    /// Copies regions of buffer memory to regions of buffer memory.
    ///
    /// # Valid usage
    /// - `src` **must** have the [`TRANSFER_SRC`] usage.
    /// - `dst` **must** have the [`TRANSFER_DST`] usage.
    /// - `copies` **must** contain at least one element.
    /// - For each [`BufferCopy`] in `copies`:
    ///     - `src_offset` **must** be less than `src.size()`, and
    ///     - `dst_offset` **must** be less than `dst.size()`, and
    ///     - `src_offset + size` **must** be less than or equal to `src.size()`, and
    ///     - `dst_offset + size` **must** be less than or equal to `dst.size`, and
    ///     - `dst_offset..dst_offset + size` **must** not overlap with any other element's
    ///       `dst_offset..dst_offset + size`, and
    ///     - if the source and destination buffers are equal:
    ///         - `src_offset..src_offset + size` **must** not overlap with any
    ///           `dst_offset..dst_offset + size` in `copies`
    ///
    /// [`TRANSFER_SRC`]: BufferUsages::TRANSFER_SRC
    /// [`TRANSFER_DST`]: BufferUsages::TRANSFER_DST
    pub fn copy_buffer(
        &mut self,
        src: &Buffer,
        dst: &Buffer,
        copies: &[BufferCopy],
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
        if copies.is_empty() {
            Err(err!(
                "`copies.len()` is zero"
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
        if src.id() == dst.id() {
            for (i, a) in copies
                .iter()
                .copied()
                .enumerate()
                .take(copies.len() - 1)
            {
                let a_src_start = a.src_offset;
                let a_dst_start = a.dst_offset;
                let a_src_end = a.src_offset + a.size.get();
                let a_dst_end = a.dst_offset + a.size.get();
                // check if `a` source overlaps with `a` destination.
                if a_src_start < a_dst_end
                    && a_dst_start < a_src_end
                {
                    Err(err!(
                        "source and destination memory ranges overlap"
                    ))?
                }
                for b in copies
                    .iter()
                    .copied()
                    .skip(i + 1)
                {
                    let b_src_start = b.src_offset;
                    let b_dst_start = b.dst_offset;
                    let b_src_end = b.src_offset + b.size.get();
                    let b_dst_end = b.dst_offset + b.size.get();
                    // check if `a` source overlaps with `b` destination and if
                    // `b` source overlaps with `a` destination
                    if (a_src_start < b_dst_end
                        && b_dst_start < a_src_end)
                        || (b_src_start < a_dst_end
                        && a_dst_start < b_src_end)
                    {
                        Err(err!(
                            "source and destination memory ranges overlap"
                        ))?
                    }
                    // check if `a` destination overlaps with `b` destination.
                    if a_dst_start < b_dst_end
                        && b_dst_start < a_dst_end
                    {
                        Err(err!(
                            "destination memory ranges overlap"
                        ))?
                    }
                }
            }
        } else {
            for (i, a) in copies
                .iter()
                .copied()
                .enumerate()
                .take(copies.len() - 1)
            {
                let a_dst_start = a.dst_offset;
                let a_dst_end = a.dst_offset + a.size.get();
                for b in copies
                    .iter()
                    .copied()
                    .skip(i + 1)
                {
                    let b_dst_start = b.dst_offset;
                    let b_dst_end = b.dst_offset + b.size.get();
                    // check if `a` destination overlaps with `b` destination.
                    if a_dst_start < b_dst_end
                        && b_dst_start < a_dst_end
                    {
                        Err(err!(
                            "destination memory ranges overlap"
                        ))?
                    }
                }
            }
        }
        self.command_buffer
            .device()
            .use_tmp_arena(|tmp_alloc| {
                let mut vk_copies = FixedVec32::with_capacity_in(
                    copies.len() as u32,
                    tmp_alloc,
                ).unwrap();
                let src_size = src.size();
                let dst_size = dst.size();
                for &copy in copies {
                    if copy.src_offset >= src_size {
                        Err(err!(
                            "`src_offset` is greater than or equal to `src.size()`"
                        ))?
                    }
                    if copy.dst_offset >= dst_size {
                        Err(err!(
                            "`dst_offset` is greater than or equal to `dst.size()`"
                        ))?
                    }
                    if copy.src_offset + copy.size.get() > src_size {
                        Err(err!(
                            "`src_offset + size` is greater than `src.size()`"
                        ))?
                    }
                    if copy.dst_offset + copy.size.get() > dst_size {
                        Err(err!(
                            "`dst_offset + size` is greater than `dst.size()`"
                        ))?
                    }
                    vk_copies.push(vk::BufferCopy2 {
                        src_offset: copy.src_offset,
                        dst_offset: copy.dst_offset,
                        size: copy.size.get(),
                        ..Default::default()
                    });
                }
                unsafe {
                    self.command_buffer
                        .device()
                        .functions()
                        .cmd_copy_buffer2(
                            self.command_buffer.handle(),
                            &vk::CopyBufferInfo2::default()
                                .src_buffer(src.handle())
                                .dst_buffer(dst.handle())
                                .regions(&vk_copies)
                        );
                }
                Ok(())
            })
    }

    /// Copies regions of buffer memory to regions of image memory.
    ///
    /// # Valid usage
    /// - `src_buffer` **must** have the [`TRANSFER_SRC`] buffer usage.
    /// - `dst_image` **must** have the [`TRANSFER_DST`] image usage.
    /// - For each [`BufferImageCopy`] in `copies`:
    ///     - `buffer_offset` **must** be a multiple of 4, and
    ///     - the copy **must** fit in the buffer as [described in the Vulkan docs], and
    ///     - `image_offset + image_extent` **must** be less than the extent of `dst_image`, and
    ///     - the number of set bits in `image_subresource.aspects` **must** be `1`, and
    ///     - `image_offset.x` **must** be a multiple of [`texel_block_extent`] width of the format
    ///       of `dst_image`, and
    ///     - `image_offset.y` **must** be a multiple of [`texel_block_extent`] height, and
    ///     - `image_offset.z` **must** be a multiple of [`texel_block_extent`] depth, and
    ///     - if `image_offset.x + image_extent.width` is not the width of the image:   
    ///         - `image_extent.width` **must** be a multiple of [`texel_block_extent`] width, and
    ///     - if `image_offset.y + image_extent.height` is not the height of the image:   
    ///         - `image_extent.height` **must** be a multiple of [`texel_block_extent`] height, and
    ///     - if `image_offset.z + image_extent.depth` is not the depth of the image:   
    ///         - `image_extent.depth` **must** be a multiple of [`texel_block_extent`] depth.
    ///
    /// [described in the Vulkan docs]: https://docs.vulkan.org/spec/latest/chapters/copies.html#copies-buffers-images-addressing
    /// [`TRANSFER_SRC`]: BufferUsages::TRANSFER_SRC
    /// [`TRANSFER_DST`]: ImageUsages::TRANSFER_DST
    /// [`texel_block_extent`]: FormatCompatibility::texel_block_extent
    pub fn copy_buffer_to_image(
        &mut self,
        src_buffer: &Buffer,
        dst_image: &Image,
        copies: &[BufferImageCopy],
    ) -> Result<(), Error> {
        if !src_buffer
            .usage()
            .contains(BufferUsages::TRANSFER_SRC)
        {
            Err(err!(
                "`src_buffer` doesn't have the `TRANSFER_SRC` usage"
            ))?
        }
        if !dst_image
            .usage()
            .contains(ImageUsages::TRANSFER_DST)
        {
            Err(err!(
                "`dst_image` doesn't have the `TRANSFER_DST` usage"
            ))?
        }
        if dst_image.samples() != SampleCountBit::X1 {
            Err(err!(
                "`dst_image.samples()` is not `X1`",
            ))?
        }
        let queue_family_index = self.command_buffer
            .pool().queue().family_index();
        let mut cache = self.command_buffer.state_cache
            .take()
            .unwrap();
        cache.insert_buffer(
            src_buffer.clone(),
            BufferState {
                queue_family_index,
                stage: vk::PipelineStageFlags2::COPY,
                access: vk::AccessFlags2::TRANSFER_READ,
            }
        );
        let format = dst_image.format();
        let is_color = format.numeric_format_color().is_some();
        let compat = format.compatibility();
        let block_size = compat.texel_block_size() as DeviceSize;
        let block_extent: [u32; 3] = compat.texel_block_extent();
        let [block_width, block_height, block_depth] = block_extent
            .map(|d| d as DeviceSize);
        let image_layers = dst_image.array_layers();
        let image_levels = dst_image.mip_levels();
        let image_extent = dst_image.extent();
        let aspects = dst_image.format().aspects();
        let buffer_size = src_buffer.size();
        self.command_buffer
            .device()
            .use_tmp_arena(|tmp_alloc| {
                let mut vk_copies = FixedVec32::with_capacity_in(
                    copies.len() as u32,
                    tmp_alloc
                ).unwrap();
                for &(mut copy) in copies {
                    if is_color
                        && !copy.buffer_offset.is_multiple_of(4)
                    {
                        Err(err!(
                            "`buffer_offset` is not a multiple of `4`",
                        ))?
                    }
                    if copy.image_subresource.mip_level >= image_levels {
                        Err(err!(
                            "`image_subresource.mip_level` `{}` is greater than or equal to `dst_image` mip levels `{}`",
                            copy.image_subresource.mip_level, image_levels,
                        ))?
                    }
                    let image_extent = image_extent.lod(copy.image_subresource.mip_level);
                    if !copy.image_offset.x.is_multiple_of(block_width as u32) {
                        Err(err!(
                            "`image_offset.x` is not a multiple of texel block width `{block_width}`"
                        ))?
                    }
                    if !copy.image_offset.y.is_multiple_of(block_height as u32) {
                        Err(err!(
                            "`image_offset.y` is not a multiple of texel block height `{block_height}`"
                        ))?
                    }
                    if !copy.image_offset.z.is_multiple_of(block_depth as u32) {
                        Err(err!(
                            "`image_offset.z` is not a multiple of texel block height `{block_depth}`"
                        ))?
                    }
                    if !copy.image_extent.width.is_multiple_of(block_width as u32)
                        && copy.image_offset.x + copy.image_extent.width != image_extent.width
                    {
                        Err(err!(
                            "`image_extent.width` is not a multiple of texel block height `{block_depth}`"
                        ))?
                    }
                    if !copy.buffer_row_length.is_multiple_of(block_width as u32) {
                        Err(err!(
                            "`buffer_row_length` is not a multiple of texel block width `{block_width}"
                        ))?
                    }
                    if !copy.buffer_image_height.is_multiple_of(block_height as u32) {
                        Err(err!(
                            "`buffer_image_height` is not a multiple of texel block height `{block_height}"
                        ))?
                    }
                    if !copy.image_extent.height.is_multiple_of(block_height as u32)
                        && copy.image_offset.y + copy.image_extent.height != image_extent.height
                    {
                        Err(err!(
                            "`image_extent.height` is not a multiple of texel block height `{block_depth}`"
                        ))?
                    }
                    if !copy.image_extent.depth.is_multiple_of(block_depth as u32)
                        && copy.image_offset.z + copy.image_extent.depth != image_extent.depth
                    {
                        Err(err!(
                            "`image_extent.depth` is not a multiple of texel block depth `{block_depth}`"
                        ))?
                    }
                    if copy.image_subresource.aspects.bits().count_ones() != 1 {
                        Err(err!(
                            "`image_subresource` aspect mask has more or less than `1` bit set",
                        ))?
                    }
                    if !aspects.contains(copy.image_subresource.aspects) {
                        Err(err!(
                            "`dst_image` doesnt contain aspect `{}`",
                            copy.image_subresource.aspects,
                        ))?
                    }
                    if copy.image_subresource.base_array_layer >= image_layers {
                        Err(err!(
                            "`base_array_layer` `{}` is greater than or equal to image layer count `{image_layers}`",
                            copy.image_subresource.base_array_layer,
                        ))?
                    }
                    let layer_count =
                        if let Some(count) = copy.image_subresource.layer_count {
                            let count = count.get();
                            if copy.image_subresource.base_array_layer + count > image_layers {
                                Err(err!(
                                    "`base_array_layer` `{}` + `layer_count` `{count}` is greater than image layer count `{image_layers}`",
                                    copy.image_subresource.base_array_layer
                                ))?
                            }
                            count
                        } else {
                            image_layers - copy.image_subresource.base_array_layer
                        } as DeviceSize;
                    if copy.image_extent.is_zero() {
                        Err(err!(
                            "`image_extent` is zero"
                        ))?
                    }
                    let width = copy.image_extent.width as DeviceSize;
                    let height = copy.image_extent.height as DeviceSize;
                    let depth = copy.image_extent.depth as DeviceSize;
                    if copy.image_offset.x + width as u32 > image_extent.width {
                        Err(err!(
                            "`image_offset.x` + `image_extent.width` (`{}`) is greater than `dst_image` extent width `{}`",
                            copy.image_offset.x + width as u32, image_extent.width,
                        ))?
                    }
                    if copy.image_offset.y + height as u32 > image_extent.height {
                        Err(err!(
                            "`image_offset.y` + `image_extent.height` (`{}`) is greater than `dst_image` extent height `{}`",
                            copy.image_offset.y + height as u32, image_extent.height,
                        ))?
                    }
                    if copy.image_offset.z + depth as u32 > image_extent.depth {
                        Err(err!(
                            "`image_offset.z` + `image_extent.depth` (`{}`) is greater than `dst_image` extent depth `{}`",
                            copy.image_offset.z + depth as u32, image_extent.depth,
                        ))?
                    }
                    if copy.buffer_row_length != 0
                        && copy.buffer_row_length < width as u32
                    {
                        Err(err!(
                            "`buffer_row_length` is not zero, but it is less than `image_extent.width` `{width}`",
                        ))?
                    }
                    if copy.buffer_image_height != 0
                        && copy.buffer_image_height < height as u32
                    {
                        Err(err!(
                            "`buffer_image_height` is not zero, but it is less than `image_extent.height` `{height}`",
                        ))?
                    }
                    let last_layer = copy.image_subresource.base_array_layer as DeviceSize + layer_count - 1;
                    let row_extent = (copy.buffer_row_length as DeviceSize).max(width).div_ceil(block_width) * block_size;
                    let slice_extent = (copy.buffer_image_height as DeviceSize).max(height).div_ceil(block_height) * row_extent;
                    let layer_extent = depth.div_ceil(block_depth) * slice_extent;
                    let last_buf_x = copy.image_extent.width as DeviceSize - 1;
                    let last_buf_y = copy.image_extent.height as DeviceSize - 1;
                    let last_buf_z = copy.image_extent.depth as DeviceSize - 1;
                    let last_address = copy.buffer_offset
                        + last_buf_x / block_width * block_size
                        + last_buf_y / block_height * row_extent
                        + last_buf_z / block_depth * slice_extent
                        + last_layer * layer_extent;
                    if last_address > buffer_size {
                        Err(err!(
                            "the greatest calculated buffer address `{}` is greater than the size of `src_buffer` `{}`",
                            last_address, buffer_size,
                        ))?
                    }
                    copy.image_subresource.layer_count = NonZeroU32::new(layer_count as u32);
                    vk_copies.push(vk::BufferImageCopy2 {
                        buffer_offset: copy.buffer_offset,
                        buffer_row_length: copy.buffer_row_length,
                        buffer_image_height: copy.buffer_image_height,
                        image_subresource: copy.image_subresource.into(),
                        image_offset: vk::Offset3D {
                            x: copy.image_offset.x as i32,
                            y: copy.image_offset.y as i32,
                            z: copy.image_offset.z as i32,
                        },
                        image_extent: copy.image_extent.into(),
                        ..Default::default()
                    });
                    unsafe {
                        cache.insert_image(
                            dst_image.clone(),
                            ImageState {
                                stage: vk::PipelineStageFlags2::COPY,
                                access: vk::AccessFlags2::TRANSFER_WRITE,
                                queue_family_index,
                                layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                            },
                            vk::ImageSubresourceRange {
                                aspect_mask: copy.image_subresource.aspects.into(),
                                base_mip_level: copy.image_subresource.mip_level,
                                level_count: 1,
                                base_array_layer: copy.image_subresource.base_array_layer,
                                layer_count: layer_count as u32,
                            },
                            &self.command_buffer.tmp_alloc,
                        );
                    }
                }
                unsafe {
                    self.command_buffer
                        .device()
                        .functions()
                        .cmd_copy_buffer_to_image2(
                            self.command_buffer.handle(),
                            &vk::CopyBufferToImageInfo2::default()
                                .src_buffer(src_buffer.handle())
                                .dst_image(dst_image.handle())
                                .dst_image_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                                .regions(&vk_copies)
                        );
                } 
                Result::<(), Error>::Ok(())
            })?;
        self.command_buffer.state_cache = Some(cache);
        Ok(())
    }
}
