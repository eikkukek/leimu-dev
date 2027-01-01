use std::alloc::Global;
use core::{
    num::NonZeroU32,
};

use tuhka::vk;

use crate::*;
use super::ResourceStateCache;
use mem::alloc_vec::FixedVec32;
use super::FrameAlloc;

/// Specifies an area a [render pass] covers.
///
/// # Valid usage
/// - [`width`] and [`height`] **must** be greater than `0`.
/// - [`width`] + [`offset_x`] **must** be less than or equal to [`max_framebuffer_width`].
/// - [`height`] + [`offset_y`] **must** be less than or equal to [`max_framebuffer_height`].
/// - Each image view of the attachments in [`RenderPassAttributes`] **must** have a width greater than or
///   equal to [`width`] + [`offset_x`]..
/// - Each image view of the attachments in [`RenderPassAttributes`] **must** have a height greater than or
///   equal to [`height`] + [`offset_y`].
///
/// [render pass]: RenderPassAttributes
/// [`width`]: Self::width
/// [`height`]: Self::height
/// [`offset_x`]: Self::offset_x
/// [`offset_y`]: Self::offset_y
/// [`max_framebuffer_width`]: GpuLimits::max_framebuffer_width
/// [`max_framebuffer_height`]: GpuLimits::max_framebuffer_height
#[derive(Clone, Copy)]
pub struct RenderArea {
    /// The `x` offset to the start of the area.
    ///
    /// The default value is `0`.
    pub offset_x: u32,
    /// The `y` offset to the start of the area.
    ///
    /// The default value is `0`.
    pub offset_y: u32,
    /// The width of the area.
    ///
    /// The default value is `1`.
    pub width: u32,
    /// The height of the area.
    ///
    /// The default value is `1`.
    pub height: u32,
}

impl Default for RenderArea {

    #[inline]
    fn default() -> Self {
        Self {
            offset_x: 0,
            offset_y: 0,
            width: 1,
            height: 1,
        }
    }
}

impl RenderArea {

    /// Creates `Self` from [`ImageExtent`].
    ///
    /// Sets offset to zero and `width` and `height` accroding to the extent.
    #[inline]
    pub fn from_extent(extent: ImageExtent) -> Self {
        Self {
            offset_x: 0,
            offset_y: 0,
            width: extent.width,
            height: extent.height,
        }
    }
}

/// Specifies to how many or which layers to render to in a [render pass].
///
/// The default value is [`Count`][Self::Count] with the value set to `1`.
///
/// If the [`multiview`] feature is not enabled, this **must** be [`Count`][Self::Count].
///
/// [render pass]: RenderPassAttributes
/// [`multiview`]: vk_11::multiview
#[derive(Clone, Copy)]
pub enum RenderLayers {
    /// Specifies a number of layers to render to.
    ///
    /// # Valid usage
    /// - This **must** be between `1` and [`max_framebuffer_layers`] inclusive.
    /// - Each attachment in [`RenderPassAttributes`] **must** have at least this many layers.
    ///
    /// [`max_framebuffer_layers`]: GpuLimits::max_framebuffer_layers
    Count(NonZeroU32),
    /// Specifies a bitmask of layers to render to.
    ///
    /// # Valid usage
    /// - The index of the most significant bit of this mask:
    ///     - **must** be less than [`max_multiview_count`], and it
    ///     - **must** be less than the number of layers in each attachment in [`RenderPassAttributes`].
    ///
    /// [`max_framebuffer_layers`]: GpuLimits::max_framebuffer_layers
    /// [`max_multiview_count`]: GpuLimits::max_multiview_count
    Mask(NonZeroU32),
}

impl Default for RenderLayers {

    #[inline]
    fn default() -> Self {
        Self::Count(unsafe { NonZeroU32::new_unchecked(1) })
    }
}

/// An attachment to resolve to in multisampled rendering.
///
/// To create an attachment use [`Self::new`].
#[derive(Clone, Copy)]
pub struct ResolveAttachment<'view> {
    image_view: &'view dyn HasImageView,
    resolve_mode: ResolveMode,
}

impl<'view> ResolveAttachment<'view> {

    /// Creates a new resolve attachment.
    ///
    /// # Valid usage
    /// - The [`Image`] of `image_view` **must** have a [sample count] of [`X1`][SampleCountBit::X1].
    /// - If `image_view` has [a non-integer] [color format], `resolve_mode` **must** be
    ///   [`ResolveMode::Average`].
    /// - If `image_view` has [an integer] [color format], `resolve_mode` **must** be
    ///   [`ResolveMode::Zero`].
    ///
    /// Additional validation rules apply when this attachment is the `resolve_attachment` of a
    /// depth/stencil attachment.
    ///
    /// [sample count]: Image::samples
    /// [a non-integer]: NumericFormat::is_integer
    /// [color format]: Format::numeric_format_color
    /// [an integer]: NumericFormat::is_integer
    #[inline]
    pub fn new(
        image_view: &'view dyn HasImageView,
        resolve_mode: ResolveMode,
    ) -> Result<Self, Error> {
        if image_view.image().samples() != SampleCountBit::X1 {
            Err(err!(
                "The `Image` of `image_view` doesn't have sample count of one",
            ))?
        }
        if image_view.aspects().contains(ImageAspects::COLOR) {
            let format = image_view.format().numeric_format_color().unwrap();
            if format.is_integer()
            {
                if resolve_mode != ResolveMode::Zero {
                    Err(err!(
                        "`format` of `image_view` is an integer format, but `resolve_mode` is not `Zero`",
                    ))?
                }
            } else if resolve_mode != ResolveMode::Average {
                Err(err!(
                    "`format` of `image_view` is a non-integer format, but `resolve_mode` is not `Average`",
                ))?
            }
        }
        Ok(Self { image_view, resolve_mode })
    }
}

/// Specifies the clear value of a [`ColorAttachment`] when `load_op` is
/// [`AttachmentLoadOp::Clear`].
///
/// # Valid usage
/// - If the [`Format`] of the attachment [is a floating point format], this **must** be [`F32`].
/// - If the [`Format`] of the attachment [is a signed integer format], this **must** be [`I32`].
/// - If the [`Format`] of the attachment [is an unsigned integer format], this **must** be [`U32`].
///
/// [is a floating point format]: NumericFormat::is_floating_point
/// [is a signed integer format]: NumericFormat::is_signed_integer
/// [is an unsigned integer format]: NumericFormat::is_unsigned_integer
/// [`F32`]: Self::F32
/// [`I32`]: Self::I32
/// [`U32`]: Self::U32
pub enum ClearColorValue {
    /// Specifies a four-component floating point color.
    F32([f32; 4]),
    /// Specifies a four-component signed integer color.
    I32([i32; 4]),
    /// Specifies a four-component unsigned integer color.
    U32([u32; 4]),
}

/// A color attachment used in [`RenderPassAttributes`].
///
/// To create an attachment use [`Self::new`].
#[derive(Clone, Copy)]
pub struct ColorAttachment<'view> {
    image_view: &'view dyn HasImageView,
    resolve_attachment: Option<ResolveAttachment<'view>>,
    load_op: AttachmentLoadOp,
    store_op: AttachmentStoreOp,
    clear_value: vk::ClearColorValue,
}

impl<'view> ColorAttachment<'view> {

    /// Creates a new color attachment.
    ///
    /// # Parameters
    /// - `image_view`: The [`ImageView`] of this attachment.
    /// - `resolve_attachment`: A [`ResolveAttachment`] used in multisampled rendering.
    /// - `load_op`: An [`AttachmentLoadOp`] value specifying how the attachment is loaded.
    /// - `store_op`: An [`AttachmentStoreOp`] value specifying how the attachment is stored.
    /// - `clear_value`:  An optional [`ClearColorValue`] value specifying the value used when
    ///   `load_op` is [`AttachmentLoadOp::Clear`].
    ///
    /// # Valid usage
    /// - The [`Image`] of `image_view` **must** have been created with the [`COLOR_ATTACHMENT`].
    /// - If `resolve_attachment` is `Some`:
    ///     - the [`Image`] of `image_view` **must** have sample count greater than one, and
    ///     - the [`Image`] of the image view used to create that attahment **must** have
    ///       been created with the [`COLOR_ATTACHMENT`] usage, and
    ///     - the [`Format`] of its image view **must** be the same as that of `image_view`.
    /// - If `load_op` is [`AttachmentLoadOp::Clear`], `clear_value` **must** be `Some`.
    /// - If `clear_value` is `Some`, the valid usage [`ClearColorValue`] applies here.
    ///
    /// [`COLOR_ATTACHMENT`]: ImageUsages::COLOR_ATTACHMENT
    pub fn new(
        image_view: &'view dyn HasImageView,
        resolve_attachment: impl Into<Option<ResolveAttachment<'view>>>,
        load_op: AttachmentLoadOp,
        store_op: AttachmentStoreOp,
        clear_value: impl Into<Option<ClearColorValue>>,
    ) -> Result<Self, Error> {
        if !image_view
            .image()
            .usage()
            .contains(ImageUsages::COLOR_ATTACHMENT)
        {
            Err(err!(
                "the `Image` of `image_view` was not created with the `COLOR_ATTACHMENT` usage",
            ))?
        }
        if image_view.subresource_range().level_count != 1 {
            Err(err!(
                "`image_view` has more than one mip level specified"
            ))?
        }
        let resolve_attachment = resolve_attachment.into();
        if let Some(attachment) = &resolve_attachment
        {
            if image_view.image().samples() == SampleCountBit::X1 {
                Err(err!(
                    "`resolve_attachment` is `Some`, but the `Image` of `image_view` has a sample count of `X1`",
                ))?
            }
            if !attachment
                .image_view
                .image()
                .usage()
                .contains(ImageUsages::COLOR_ATTACHMENT)
            {
                Err(err!(
                    "the `Image` of the `image_view` of `resolve_attachment` was not created with the `COLOR_ATTACHMENT` usage",
                ))?
            }
            if attachment.image_view.format() != image_view.format() {
                Err(err!(
                    "`image_view` and the `image_view` of `resolve_attachment` have different formats",
                ))?
            }
            if attachment.image_view.subresource_range().level_count != 1 {
                Err(err!(
                    "the `image_view` of `resolve_attachment` has more than one mip level specified"
                ))?
            }
        }
        let mut vk_clear_value = vk::ClearColorValue {
            float32: [0.0; 4]
        };
        if let Some(clear_value) = clear_value.into() {
            let numeric_format = image_view.format().numeric_format_color().unwrap();
            if numeric_format.is_floating_point() {
                if let ClearColorValue::F32(value) = clear_value {
                    vk_clear_value = vk::ClearColorValue {
                        float32: value,
                    };
                } else {
                    Err(err!(
                        "`numeric_format_color` is a floating point format, but `clear_value` is not `F32`",
                    ))?
                }
            } else if numeric_format.is_signed_integer() {
                if let ClearColorValue::I32(value) = clear_value {
                    vk_clear_value = vk::ClearColorValue {
                        int32: value,
                    };
                } else {
                    Err(err!(
                        "`numeric_format_color` is a signed integer format, but `clear_value` is not `I32`",
                    ))?
                }
            } else if numeric_format.is_unsigned_integer() {
                if let ClearColorValue::U32(value) = clear_value {
                    vk_clear_value = vk::ClearColorValue {
                        uint32: value,
                    };
                } else {
                    Err(err!(
                        "`numeric_format_color` is an unsigned integer format, but `clear_value` is not `U32`",
                    ))?
                }
            } else {
                // no enumerated format is `Sfixed5` or `Bool` currently
                unreachable!()
            }
        } else if load_op == AttachmentLoadOp::Clear {
            Err(err!(
                "`load_op` is `Clear`, but `clear_value` is `None`"
            ))?
        }
        Ok(Self {
            image_view,
            resolve_attachment,
            load_op,
            store_op,
            clear_value: vk_clear_value,
        })
    }

    fn as_attachment(
        &self,
        state_cache: &mut ResourceStateCache,
        queue_family_index: u32,
        tmp_alloc: &FrameAlloc,
    ) -> (vk::RenderingAttachmentInfo<'static>, u32, u32, u32) {
        unsafe {
            state_cache.image_views.insert(self.image_view.get_view().clone());
            state_cache.insert_image(
                self.image_view.image().clone(),
                ImageState {
                    stage: vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
                    access: vk::AccessFlags2::COLOR_ATTACHMENT_WRITE
                        | vk::AccessFlags2::COLOR_ATTACHMENT_READ,
                    layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                    queue_family_index,
                },
                self.image_view.subresource_range(),
                tmp_alloc,
            );
        }
        let mut attachment = vk::RenderingAttachmentInfo {
            image_view: self.image_view.get_view().handle(),
            image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            load_op: self.load_op.into(),
            store_op: self.store_op.into(),
            clear_value: vk::ClearValue {
                color: self.clear_value,
            },
            ..Default::default()
        };
        let ImageExtent { mut width, mut height, .. } = self.image_view
            .image()
            .extent()
            .lod(self.image_view.subresource_range().base_mip_level);
        let mut layer_count = self.image_view.subresource_range().layer_count;
        if let Some(ResolveAttachment { image_view, resolve_mode }) = &self.resolve_attachment {
            unsafe {
                state_cache.image_views.insert(image_view.get_view().clone());
                state_cache.insert_image(
                    image_view.image().clone(),
                    ImageState {
                        stage: vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
                        access: vk::AccessFlags2::COLOR_ATTACHMENT_WRITE
                            | vk::AccessFlags2::COLOR_ATTACHMENT_READ,
                        layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                        queue_family_index,
                    },
                    image_view.subresource_range(),
                    tmp_alloc,
                );
            }
            attachment.resolve_mode = (*resolve_mode).into();
            attachment.resolve_image_view = image_view.get_view().handle();
            attachment.resolve_image_layout = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;
            let extent = image_view
                .image().extent()
                .lod(image_view.subresource_range().base_mip_level);
            width = width.min(extent.width);
            height = height.min(extent.height);
            layer_count = layer_count.min(image_view.subresource_range().layer_count);
        }
        (attachment, width, height, layer_count)
    }
}

/// Specifies the clear value of a [`DepthStencilAttachment`] when `load_op` is
/// [`AttachmentLoadOp::Clear`].
#[derive(Clone, Copy)]
pub struct ClearDepthStencilValue {
    /// The clear value of the depth aspect.
    pub depth: f32,
    /// The clear value of the stencil aspect.
    pub stencil: u32,
}

#[derive(Default, Clone)]
enum DepthStencilInternal<'view> {
    #[default]
    None,
    Depth {
        image_view: &'view dyn HasImageView,
        resolve_attachment: Option<ResolveAttachment<'view>>,
        load_op: AttachmentLoadOp,
        store_op: AttachmentStoreOp,
    },
    Stencil {
        image_view: &'view dyn HasImageView,
        resolve_attachment: Option<ResolveAttachment<'view>>,
        load_op: AttachmentLoadOp,
        store_op: AttachmentStoreOp,
    },
    DepthStencil {
        image_view: &'view dyn HasImageView,
        resolve_attachment: Option<(&'view dyn HasImageView, ResolveMode, ResolveMode)>,
        load_op: AttachmentLoadOp,
        store_op: AttachmentStoreOp,
    }
}

/// Contains the depth and stencil attachments of a [`RenderPassAttributes`].
///
/// To create this attachment, see [`none`], [`depth`], [`stencil`] and [`depth_stencil`].
///
/// [`none`]: Self::none
/// [`depth`]: Self::depth
/// [`stencil`]: Self::stencil
/// [`depth_stencil`]: Self::depth_stencil
#[derive(Default, Clone)]
pub struct DepthStencilAttachment<'veiw> {
    inner: DepthStencilInternal<'veiw>,
    clear_value: vk::ClearDepthStencilValue,
}

impl<'view> DepthStencilAttachment<'view> {
    
    /// Creates an attachment with neither depth or stencil attachments.
    ///
    /// Equal to `Self::builder().build().unwrap()`.
    #[inline]
    pub fn none() -> Self {
        Self::default()
    }

    /// Creates a depth-only attachment.
    ///
    /// # Parameters
    /// - `image_view`: The [`ImageView`] of this attachment.
    /// - `resolve_attachment`: A [`ResolveAttachment`] used in multisampled rendering.
    /// - `load_op`: An [`AttachmentLoadOp`] value specifying how the attachment is loaded.
    /// - `store_op`: An [`AttachmentStoreOp`] value specifying how the attachment is stored.
    /// - `clear_value`:  An optional [`ClearDepthStencilValue`] value specifying the value used when
    ///   `load_op` is [`AttachmentLoadOp::Clear`].
    ///
    /// # Valid usage
    /// - The [`Image`] of `image_view` **must** have been created with the
    ///   [`DEPTH_STENCIL_ATTACHMENT`] usage.
    /// - `image_view` **must** have only a [depth aspect].
    /// - If `resolve_attachment` is `Some`:
    ///     - the [`Image`] of `image_view` **must** have sample count greater than one, and
    ///     - the [`Image`] of the `image_view` used to create that attahment **must**
    ///       have been created with the [`DEPTH_STENCIL_ATTACHMENT`] usage, and
    ///     - the [`Format`] of its image view **must** be the same as that of `image_view` and,
    ///     - the `resolve_mode` **must** be supported as specified by
    ///       [`GpuDepthStencilResolveLimits::supported_depth_resolve_modes`].
    /// - If `load_op` is [`AttachmentLoadOp::Clear`], `clear_value` **must** be `Some`.
    ///
    /// [`DEPTH_STENCIL_ATTACHMENT`]: ImageUsages::DEPTH_STENCIL_ATTACHMENT
    /// [depth aspect]: ImageAspects::DEPTH
    pub fn depth(
        image_view: &'view dyn HasImageView,
        resolve_attachment: impl Into<Option<ResolveAttachment<'view>>>,
        load_op: AttachmentLoadOp,
        store_op: AttachmentStoreOp,
        clear_value: impl Into<Option<ClearDepthStencilValue>>,
    ) -> Result<Self, Error> {
        let resolve_attachment = resolve_attachment.into();
        let clear_value = clear_value.into();
        if !image_view.image()
            .usage()
            .contains(ImageUsages::DEPTH_STENCIL_ATTACHMENT)
        {
            Err(err!(
                "the `Image` of `image_view` was not created with the `DEPTH_STENCIL_ATTACHMENT` usage",
            ))?
        }
        if image_view.subresource_range().level_count != 1 {
            Err(err!(
                "`image_view` has more than one mip level specified"
            ))?
        }
        if !image_view.aspects().contains(ImageAspects::DEPTH) {
            Err(err!(
                "`image_view` doesn't have a `DEPTH` aspect",
            ))?
        }
        if image_view.aspects().contains(ImageAspects::STENCIL) {
            Err(err!(
                "`image_view` has a `STENCIL` aspect",
            ))?
        }
        if let Some(attachment) = &resolve_attachment
        {
            if image_view.image().samples() == SampleCountBit::X1 {
                Err(err!(
                    "`resolve_attachment` is `Some`, but the `Image` of `image_view` has a sample count of `X1`",
                ))?
            }
            if attachment.image_view.subresource_range().level_count != 1 {
                Err(err!(
                    "the `image_view` of `resolve_attachment` has more than one mip level specified"
                ))?
            }
            if !attachment
                .image_view
                .image()
                .usage()
                .contains(ImageUsages::DEPTH_STENCIL_ATTACHMENT)
            {
                Err(err!(
                    "the `Image` of the `image_view` of `resolve_attachment` was not created with the `DEPTH_STENCIL_ATTACHMENT` usage",
                ))?
            }
            if attachment.image_view.format() != image_view.format() {
                Err(err!(
                    "`image_view` and the `image_view of `resolve_attachment` have different formats",
                ))?
            }
            let supported_modes = image_view
                .device()
                .gpu_info()
                .limits
                .depth_stencil_resolve_limits()
                .supported_depth_resolve_modes;
            if !supported_modes.contains(attachment.resolve_mode.to_flags())
            {
                Err(err!(
                    "the `{:?}` resolve mode is not supported for depth attachments (supported modes are `{supported_modes}`)",
                    attachment.resolve_mode,
                ))?
            }
        }
        let mut vk_clear_value = vk::ClearDepthStencilValue {
            depth: 0.0,
            stencil: 0,
        };
        if let Some(clear_value) = clear_value {
            vk_clear_value = vk::ClearDepthStencilValue {
                depth: clear_value.depth,
                stencil: clear_value.stencil,
            };
        } else if load_op == AttachmentLoadOp::Clear {
            Err(err!(
                "`load_op` is `Clear`, but `clear_value` is `None`",
            ))?
        }
        Ok(Self { inner: DepthStencilInternal::Depth {
            image_view,
            resolve_attachment,
            load_op,
            store_op,
        }, clear_value: vk_clear_value})
    }

    /// Creates a stencil-only attachment.
    ///
    /// # Parameters
    /// - `image_view`: The [`ImageView`] of this attachment.
    /// - `resolve_attachment`: A [`ResolveAttachment`] used in multisampled rendering.
    /// - `load_op`: An [`AttachmentLoadOp`] value specifying how the attachment is loaded.
    /// - `store_op`: An [`AttachmentStoreOp`] value specifying how the attachment is stored.
    /// - `clear_value`:  An optional [`ClearDepthStencilValue`] value specifying the value used when
    ///   `load_op` is [`AttachmentLoadOp::Clear`].
    ///
    /// # Valid usage
    /// - The [`Image`] of `image_view` **must** have been created with the
    ///   [`DEPTH_STENCIL_ATTACHMENT`] usage.
    /// - `image_view` **must** have only a [stencil aspect].
    /// - If `resolve_attachment` is `Some`:
    ///     - the [`Image`] of `image_view` **must** have sample count greater than one, and
    ///     - the [`Image`] of the `image_view` used to create that attahment **must**
    ///       have been created with the [`DEPTH_STENCIL_ATTACHMENT`] usage, and
    ///     - the [`Format`] of its image view **must** be the same as that of `image_view` and,
    ///     - the `resolve_mode` **must** be supported as specified by
    ///       [`GpuDepthStencilResolveLimits::supported_stencil_resolve_modes`].
    /// - If `load_op` is [`AttachmentLoadOp::Clear`], `clear_value` **must** be `Some`.
    ///
    /// [stencil aspect]: ImageAspects::STENCIL
    /// [`DEPTH_STENCIL_ATTACHMENT`]: ImageUsages::DEPTH_STENCIL_ATTACHMENT
    #[inline]
    pub fn stencil(
        image_view: &'view dyn HasImageView,
        resolve_attachment: impl Into<Option<ResolveAttachment<'view>>>,
        load_op: AttachmentLoadOp,
        store_op: AttachmentStoreOp,
        clear_value: impl Into<Option<ClearDepthStencilValue>>,
    ) -> Result<Self, Error> {
        let resolve_attachment = resolve_attachment.into();
        let clear_value = clear_value.into();
        if !image_view.image()
            .usage()
            .contains(ImageUsages::DEPTH_STENCIL_ATTACHMENT)
        {
            Err(err!(
                "the `Image` of `image_view` was not created with the `DEPTH_STENCIL_ATTACHMENT` usage",
            ))?
        }
        if image_view.subresource_range().level_count != 1 {
            Err(err!(
                "`image_view` has more than one mip level specified"
            ))?
        }
        if !image_view.aspects().contains(ImageAspects::STENCIL) {
            Err(err!(
                "`image_view` doesn't have a `STENCIL` aspect",
            ))?
        }
        if image_view.aspects().contains(ImageAspects::DEPTH) {
            Err(err!(
                "`image_view` has a `DEPTH` aspect",
            ))?
        }
        if let Some(attachment) = &resolve_attachment
        {
            if image_view.image().samples() == SampleCountBit::X1 {
                Err(err!(
                    "`resolve_attachment` is `Some`, but the `Image` of `image_view` has a sample count of `X1`",
                ))?
            }
            if !attachment
                .image_view
                .image()
                .usage()
                .contains(ImageUsages::DEPTH_STENCIL_ATTACHMENT)
            {
                Err(err!(
                    "the `Image` of the `image_view` of `resolve_attachment` was not created with the `DEPTH_STENCIL_ATTACHMENT` usage",
                ))?
            }
            if attachment.image_view.format() != image_view.format() {
                Err(err!(
                    "`image_view` and the `image_view of `resolve_attachment` have different formats",
                ))?
            }
            if attachment.image_view.subresource_range().level_count != 1 {
                Err(err!(
                    "the `image_view` of `resolve_attachment` has more than one mip level specified"
                ))?
            }
            let supported_modes = image_view
                .device()
                .gpu_info()
                .limits
                .depth_stencil_resolve_limits()
                .supported_stencil_resolve_modes;
            if !supported_modes.contains(attachment.resolve_mode.to_flags())
            {
                Err(err!(
                    "the `{:?}` resolve mode is not supported for stencil attachments (supported modes are `{supported_modes}`)",
                    attachment.resolve_mode,
                ))?
            }
        }
        let mut vk_clear_value = vk::ClearDepthStencilValue {
            depth: 0.0,
            stencil: 0,
        };
        if let Some(clear_value) = clear_value {
            vk_clear_value = vk::ClearDepthStencilValue {
                depth: clear_value.depth,
                stencil: clear_value.stencil,
            };
        } else if load_op == AttachmentLoadOp::Clear {
            Err(err!(
                "`load_op` is `Clear`, but `clear_value` is `None`",
            ))?
        }
        Ok(Self { inner: DepthStencilInternal::Stencil {
            image_view,
            resolve_attachment,
            load_op,
            store_op,
        }, clear_value: vk_clear_value})
    }

    /// Creates a depth/stencil attachment.
    ///
    /// # Parameters
    /// - `image_view`: the image view of the depth/stencil attachment.
    /// - `resolve_attachment`: an optional `(image_view, depth_resolve_mode, stencil_resolve_mode)`
    ///   tuple specifying a resolve image view and resolve modes used to resolve the attachment in
    ///   multisampled rendering.
    /// - `load_op`: specifies how the attachment is loaded.
    /// - `store_op`: specifies how the attachment is stored.
    /// - `clear_value`:  An optional [`ClearDepthStencilValue`] value specifying the value used when
    ///   `load_op` is [`AttachmentLoadOp::Clear`].
    ///
    /// # Valid usage
    /// - The [`Image`] of `image_view` **must** have been created with the
    ///   [`DEPTH_STENCIL_ATTACHMENT`] usage.
    /// - `image_view` **must** have both a [depth aspect] and a [stencil aspect].
    /// - If `resolve_attachment` is `Some`:
    ///     - the [`Image`] of `image_view` **must** have sample count greater than one, and
    ///     - the [`Image`] of `resolve_attachment.0` **must** have a [sample count] of [`X1`][SampleCountBit::X1] and
    ///       it **must** have been created with the [`DEPTH_STENCIL_ATTACHMENT`] usage,
    ///     - the [`Format`] of `resolve_attachment.0` **must** be the same as that of `image_view`, and
    ///     - `resolve_attachment.1` **must** be a supported [`ResolveMode`] as specified by
    ///       [`GpuDepthStencilResolveLimits::supported_depth_resolve_modes`], and
    ///     - `resolve_attachment.2` **must** be supported [`ResolveMode`] as specified by
    ///       [`GpuDepthStencilResolveLimits::supported_stencil_resolve_modes`], and
    ///     - if [`GpuDepthStencilResolveLimits::independent_resolve`] is not supported
    ///       `resolve_attachment.1` and `resolve_attachment.2` **must** be equal.
    /// - If `load_op` is [`AttachmentLoadOp::Clear`], `clear_value` **must** be `Some`.
    ///
    /// [depth aspect]: ImageAspects::DEPTH
    /// [stencil aspect]: ImageAspects::STENCIL
    /// [`DEPTH_STENCIL_ATTACHMENT`]: ImageUsages::DEPTH_STENCIL_ATTACHMENT
    pub fn depth_stencil(
        image_view: &'view dyn HasImageView,
        resolve_attachment: impl Into<Option<(&'view dyn HasImageView, ResolveMode, ResolveMode)>>,
        load_op: AttachmentLoadOp,
        store_op: AttachmentStoreOp,
        clear_value: impl Into<Option<ClearDepthStencilValue>>,
    ) -> Result<Self, Error> {
        let resolve_attachment = resolve_attachment.into();
        let clear_value = clear_value.into();
        if !image_view.image()
            .usage()
            .contains(ImageUsages::DEPTH_STENCIL_ATTACHMENT)
        {
            Err(err!(
                "the `Image` of `image_view` was not created with the `DEPTH_STENCIL_ATTACHMENT` usage",
            ))?
        }
        if image_view.subresource_range().level_count != 1 {
            Err(err!(
                "`image_view` has more than one mip level specified"
            ))?
        }
        let aspects = image_view.aspects();
        if !aspects.contains(ImageAspects::DEPTH) {
            Err(err!(
                "`image_view` doesn't have a `DEPTH` aspect",
            ))?
        }
        if !aspects.contains(ImageAspects::STENCIL) {
            Err(err!(
                "`image_view` doesn't have a `STENCIL` aspect",
            ))?
        }
        let format = image_view.format();
        if let Some((resolve_view, depth_mode, stencil_mode)) = &resolve_attachment {
            if image_view.image().samples() == SampleCountBit::X1 {
                Err(err!(
                    "`resolve_attachment` is `Some`, but the `Image` of `image_view` has a sample count of `X1`",
                ))?
            }
            let resolve_image = resolve_view.image();
            if resolve_image.samples() != SampleCountBit::X1 {
                Err(err!(
                    "`resolve_attachment.0` doesn't have a sample count of one",
                ))?
            }
            if !resolve_image.usage().contains(ImageUsages::DEPTH_STENCIL_ATTACHMENT) {
                Err(err!(
                    "the `Image` of `resolve_attachment.0` was not created with the `DEPTH_STENCIL_ATTACHMENT` usage",
                ))?
            }
            if resolve_view.format() != format {
                Err(err!(
                    "`resolve_attachment.0` and `image_view` have different formats",
                ))?
            }
            if resolve_view.subresource_range().level_count != 1 {
                Err(err!(
                    "the `image_view` of `resolve_attachment` has more than one mip level specified"
                ))?
            }
            let limits = image_view
                .device()
                .gpu_info()
                .limits
                .depth_stencil_resolve_limits();
            if !limits.supported_depth_resolve_modes.contains(depth_mode.to_flags()) {
                Err(err!(
                    "the `{depth_mode:?}` resolve mode is not supported for depth attachments (supported modes are `{}`)",
                    limits.supported_depth_resolve_modes,
                ))?
            }
            if !limits.supported_stencil_resolve_modes.contains(stencil_mode.to_flags()) {
                Err(err!(
                    "the `{stencil_mode:?}` resolve mode is not supported for stencil attachments (supported modes are `{}`)",
                    limits.supported_stencil_resolve_modes,
                ))?
            }
            if depth_mode != stencil_mode &&
                !limits.independent_resolve
            {
                Err(err!(
                    "depth resolve mode and stencil resolve mode are different, but `independent_resolve` is not supported",
                ))?
            }
        }
        let mut vk_clear_value = vk::ClearDepthStencilValue {
            depth: 0.0,
            stencil: 0,
        };
        if let Some(clear_value) = clear_value {
            vk_clear_value = vk::ClearDepthStencilValue {
                depth: clear_value.depth,
                stencil: clear_value.stencil,
            };
        } else if load_op == AttachmentLoadOp::Clear {
            Err(err!(
                "`load_op` is `Clear`, but `clear_value` is `None`",
            ))?
        }
        Ok(Self { inner: DepthStencilInternal::DepthStencil {
            image_view,
            resolve_attachment,
            load_op,
            store_op,
        }, clear_value: vk_clear_value,})
    }

    /// Gets the number of samples in the attachments, if this is not [`none`].
    ///
    /// [`none`]: Self::none
    #[inline]
    pub fn samples(&self) -> Option<SampleCountBit> {
        Some(match &self.inner {
            DepthStencilInternal::None => None?,
            DepthStencilInternal::Depth { image_view, .. } => image_view
                .image().samples(),
            DepthStencilInternal::Stencil { image_view, .. } => image_view
                .image().samples(),
            DepthStencilInternal::DepthStencil { image_view, .. } =>
                image_view.image().samples(),
        })
    }

    fn to_attachments(
        &self,
        state_cache: &mut ResourceStateCache,
        queue_family_index: u32,
        tmp_alloc: &FrameAlloc,
    ) -> (
        Option<vk::RenderingAttachmentInfo<'static>>,
        Option<vk::RenderingAttachmentInfo<'static>>,
        u32, u32, u32,
    ) {
        match &self.inner {
            DepthStencilInternal::None => (None, None, u32::MAX, u32::MAX, u32::MAX),
            DepthStencilInternal::Depth { image_view, resolve_attachment, store_op, load_op, } => {
                let layout = vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL;
                unsafe {
                    state_cache.image_views.insert(image_view.get_view().clone());
                    state_cache.insert_image(
                        image_view.image().clone(),
                        ImageState {
                            stage: vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS,
                            access: vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE
                                | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ,
                            layout,
                            queue_family_index,
                        },
                        image_view.subresource_range(),
                        tmp_alloc,
                    );
                }
                let mut attachment = vk::RenderingAttachmentInfo {
                    image_view: image_view.get_view().handle(),
                    image_layout: layout,
                    load_op: (*load_op).into(),
                    store_op: (*store_op).into(),
                    clear_value: vk::ClearValue { depth_stencil: self.clear_value },
                    ..Default::default()
                };
                let ImageExtent { mut width, mut height, .. } = image_view
                    .image()
                    .extent()
                    .lod(image_view.subresource_range().base_mip_level);
                let mut layer_count = image_view.subresource_range().layer_count;
                if let Some(ResolveAttachment { image_view, resolve_mode }) = resolve_attachment {
                    attachment.resolve_mode = (*resolve_mode).into();
                    attachment.resolve_image_view = image_view.get_view().handle();
                    unsafe {
                        state_cache.image_views.insert(image_view.get_view().clone());
                        state_cache.insert_image(
                            image_view.image().clone(),
                            ImageState {
                                stage: vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS,
                                access: vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE
                                    | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ,
                                layout,
                                queue_family_index,
                            },
                            image_view.subresource_range(),
                            tmp_alloc,
                        );
                    }
                    attachment.resolve_image_layout = layout;
                    let extent = image_view
                        .image().extent()
                        .lod(image_view.subresource_range().base_mip_level);
                    width = width.min(extent.width);
                    height = height.min(extent.height);
                    layer_count = layer_count.min(image_view.subresource_range().layer_count);
                }
                (
                    Some(attachment),
                    None,
                    width, height,
                    layer_count,
                )
            },
            DepthStencilInternal::Stencil { image_view, resolve_attachment, load_op, store_op } => {
                let layout = vk::ImageLayout::STENCIL_ATTACHMENT_OPTIMAL;
                unsafe {
                    state_cache.image_views.insert(image_view.get_view().clone());
                    state_cache.insert_image(
                        image_view.image().clone(),
                        ImageState {
                            stage: vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS,
                            access: vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE
                                | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ,
                            layout,
                            queue_family_index,
                        },
                        image_view.subresource_range(),
                        tmp_alloc,
                    );
                }
                let mut attachment = vk::RenderingAttachmentInfo {
                    image_view: image_view.get_view().handle(),
                    image_layout: layout,
                    load_op: (*load_op).into(),
                    store_op: (*store_op).into(),
                    clear_value: vk::ClearValue { depth_stencil: self.clear_value },
                    ..Default::default()
                };
                let ImageExtent { mut width, mut height, .. } = image_view.image().extent();
                let mut layer_count = image_view.subresource_range().layer_count;
                if let Some(ResolveAttachment { image_view, resolve_mode }) = resolve_attachment {
                    attachment.resolve_mode = (*resolve_mode).into();
                    attachment.resolve_image_view = image_view.get_view().handle();
                    unsafe {
                        state_cache.image_views.insert(image_view.get_view().clone());
                        state_cache.insert_image(
                            image_view.image().clone(),
                            ImageState {
                                stage: vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS,
                                access: vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE
                                    | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ,
                                layout,
                                queue_family_index,
                            },
                            image_view.subresource_range(),
                            tmp_alloc,
                        );
                    }
                    attachment.resolve_image_layout = layout;
                    let extent = image_view.image().extent();
                    width = width.min(extent.width);
                    height = height.min(extent.height);
                    layer_count = layer_count.min(image_view.subresource_range().layer_count);
                }
                (
                    None,
                    Some(attachment),
                    width, height,
                    layer_count,
                )
            },
            DepthStencilInternal::DepthStencil { image_view, resolve_attachment, load_op, store_op } => {
                let layout = vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
                let [mut depth_attachment, mut stencil_attachment ] = [vk::RenderingAttachmentInfo {
                    image_view: image_view.get_view().handle(),
                    image_layout: layout,
                    load_op: (*load_op).into(),
                    store_op: (*store_op).into(),
                    clear_value: vk::ClearValue { depth_stencil: self.clear_value },
                    ..Default::default()
                }; 2];
                unsafe {
                    state_cache.image_views.insert(image_view.get_view().clone());
                    state_cache.insert_image(
                        image_view.image().clone(),
                        ImageState {
                            stage: vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS,
                            access: vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE
                                | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ,
                            layout,
                            queue_family_index,
                        },
                        image_view.subresource_range(),
                        tmp_alloc,
                    );
                }
                let ImageExtent { mut width, mut height, .. } = image_view.image().extent();
                let mut layer_count = image_view.subresource_range().layer_count;
                if let Some((image_view, depth_mode, stencil_mode)) = resolve_attachment {
                    state_cache.image_views.insert(image_view.get_view().clone());
                    unsafe {
                        state_cache.insert_image(
                            image_view.image().clone(),
                            ImageState {
                                stage: vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS,
                                access: vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE
                                    | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ,
                                layout,
                                queue_family_index,
                            },
                            image_view.subresource_range(),
                            tmp_alloc,
                        );
                    }
                    depth_attachment.resolve_mode = (*depth_mode).into();
                    depth_attachment.resolve_image_view = image_view.get_view().handle();
                    depth_attachment.resolve_image_layout = layout;
                    stencil_attachment.resolve_mode = (*stencil_mode).into();
                    stencil_attachment.resolve_image_view = image_view.get_view().handle();
                    stencil_attachment.resolve_image_layout = layout;
                    let extent = image_view.image().extent();
                    width = width.min(extent.width);
                    height = height.min(extent.height);
                    layer_count = layer_count.min(image_view.subresource_range().layer_count);
                }
                (
                    Some(depth_attachment),
                    Some(stencil_attachment),
                    width, height,
                    layer_count,
                )
            },
        }
    }
}

/// Parameters of a [render pass].
///
/// [render pass]: CommandBufferRecorder::render_pass
#[derive(Default)]
pub struct RenderPassAttributes<'a, 'b> {
    /// An optional debug tag of this render pass.
    pub tag: Option<&'b str>,
    /// The area rendered to.
    ///
    /// # Valid usage
    /// The valid usage of this field is documented in [`RenderArea`].
    pub render_area: RenderArea,
    /// How many layers or which layers to render to.
    ///
    /// # Valid usage
    /// The valid usage of this field is documented in [`RenderLayers`].
    pub layers: RenderLayers,
    /// Specifies the color attachments of this render pass.
    ///
    /// These are the `Output` variables in a fragment shader.
    ///
    /// # Valid usage
    /// In addition to the [valid usages] of in `ColorAttachment`:
    /// - Each color attachment **must** have the same number of samples, and that number **must**
    ///   be the same as the number of samples in [`depth_stencil_attachment`], and
    /// - the sample count of these attachments **must** be contained in
    ///   [`GpuLimits::framebuffer_color_samples`]
    ///
    /// [`depth_stencil_attachment`]: Self::depth_stencil_attachment
    /// [valid usages]: ColorAttachment#valid-usage
    pub color_attachments: &'a [ColorAttachment<'b>],
    /// Specifies the depth and stencil attachments.
    ///
    /// # Valid usage
    /// In addition to the valid usages documented in [`DepthStencilAttachment`]:
    /// - Th number of samples queried with [`DepthStencilAttachment::samples`] **must** be the
    ///   same as the sample count of each attachment in [`color_attachments`].
    ///
    /// [`color_attachments`]: Self::color_attachments
    pub depth_stencil_attachment: DepthStencilAttachment<'b>,
}

enum BoundPipeline<'a> {
    None,
    Vertex {
        pipeline: &'a VertexPipeline,
        ctx: PipelineStateContext<'a>,
        descriptor_status: FixedVec32<DescriptorSetStatus<'a>, &'a dyn Allocator>,
        bound_vertex_buffers: bool,
        bound_index_buffer: bool,
    },
    Mesh {
        pipeline: &'a MeshPipeline,
        ctx: PipelineStateContext<'a>,
        descriptor_status: FixedVec32<DescriptorSetStatus<'a>, &'a dyn Allocator>,
    }
}

impl<'a> BoundPipeline<'a> {

    fn vertex(
        pipeline: &'a VertexPipeline,
        alloc: &'a dyn Allocator,
    ) -> Self {
        let ctx = PipelineStateContext {
            inner: PipelineStateContextInner::Dynamic(PipelineStateContextDynamic {
                dynamic_states: pipeline.dynamic_state(),
            }),
            color_attachment_count: pipeline.color_formats().len() as u32,
            line_rasterization_mode: pipeline.initial_state().line_rasterization_mode.mode,
            stippled_lines: pipeline.initial_state().line_stipple_enable.enable,
            vertex_input_variables: pipeline.vertex_input_variables(),
            deny_non_zero_first_instance: pipeline
                .initial_deny_non_zero_first_instance(),
        };
        let layout = pipeline.layout();
        let mut descriptor_status = FixedVec32::with_capacity_in(
            layout.set_layouts().len() as u32,
            alloc
        ).expect("allocation with `alloc` failed");
        for (set, count) in layout
            .bindings_per_set()
            .iter().copied().enumerate_u32()
        {
            let mut bindings = FixedVec32::with_capacity_in(
                count,
                alloc
            ).expect("allocation with `alloc` failed");
            bindings.extend(layout.resources()
                .iter()
                .filter_map(|r| (r.set == set).then_some(DescriptorBindingStatus {
                    binding: r.binding,
                    is_bound: false,
                }))
            );
            descriptor_status.push(DescriptorSetStatus {
                bindings,
            });
        }
        Self::Vertex {
            pipeline,
            ctx,
            descriptor_status,
            bound_vertex_buffers: false,
            bound_index_buffer: false,
        }
    }

    fn mesh(
        pipeline: &'a MeshPipeline,
        alloc: &'a dyn Allocator
    ) -> Self {
        let ctx = PipelineStateContext {
            inner: PipelineStateContextInner::Dynamic(PipelineStateContextDynamic {
                dynamic_states: pipeline.dynamic_state(),
            }),
            color_attachment_count: pipeline.color_formats().len() as u32,
            line_rasterization_mode: pipeline.initial_state().line_rasterization_mode.mode,
            stippled_lines: pipeline.initial_state().line_stipple_enable.enable,
            vertex_input_variables: &[],
            deny_non_zero_first_instance: false,
        };
        let layout = pipeline.layout();
        let mut descriptor_status = FixedVec32::with_capacity_in(
            layout.set_layouts().len() as u32,
            alloc
        ).expect("allocation with `alloc` failed");
        for (set, count) in layout
            .bindings_per_set()
            .iter().copied().enumerate_u32()
        {
            let mut bindings = FixedVec32::with_capacity_in(
                count,
                alloc
            ).expect("allocation with `alloc` failed");
            bindings.extend(layout.resources()
                .iter()
                .filter_map(|r| (r.set == set).then_some(DescriptorBindingStatus {
                    binding: r.binding,
                    is_bound: false,
                }))
            );
            descriptor_status.push(DescriptorSetStatus {
                bindings,
            });
        }
        Self::Mesh {
            pipeline,
            ctx,
            descriptor_status,
        }
    }

    #[inline]
    fn ctx_mut(&mut self) -> Option<&mut PipelineStateContext<'a>> {
        match self {
            Self::Vertex { ctx, .. } |
            Self::Mesh { ctx, .. } => Some(ctx),
            Self::None => None,
        }
    }
}

/// An actively recording render pass.
///
/// To record a render pass use the [`CommandBufferRecorder::render_pass`] method.
pub struct ActiveRenderPass<'a, 'b, 'buffer> {
    tag: Option<&'b str>,
    layers: RenderLayers,
    color_attachments: FixedVec32<ColorAttachment<'b>, &'b dyn Allocator>,
    depth_stencil_attachment: DepthStencilAttachment<'b>,
    recorder: &'a mut CommandBufferRecorder<'buffer>,
    bound_pipeline: BoundPipeline<'b>,
    render_area: RenderArea,
    binding_strides: FixedVec32<(u32, u32), &'b dyn Allocator>,
}

impl<'buffer> CommandBufferRecorder<'buffer> {

    /// Starts recording a render pass.
    ///
    /// # Valid usage
    /// In addition to the valid usages of [`RenderPassAttributes`]:
    /// - The queue of the command buffer **must** support graphics operations (its [queue flags]
    ///   **must** contain the [`GRAPHICS`] bit).
    ///
    /// [queue flags]: DeviceQueue::flags
    /// [`GRAPHICS`]: QueueFlags::GRAPHICS
    pub fn render_pass<'b>(
        &mut self,
        attributes: RenderPassAttributes<'_, 'b>,
        alloc: Option<&'b dyn Allocator>,
    ) -> Result<ActiveRenderPass<'_, 'b, 'buffer>, Error>
    {
        if let Some(tag) = &attributes.tag {
            log::trace!("validating `render_pass` `{tag}`");
        }
        if !self.command_buffer
            .pool()
            .queue()
            .flags().contains(QueueFlags::GRAPHICS)
        {
            Err(err!(
                "the queue of this command buffer doesn't support graphics operations",
            ))?
        }
        let alloc = alloc.unwrap_or(&Global);
        self.command_buffer.signal_sync_scope |= vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT;
        if attributes.render_area.width == 0 {
            Err(err!(
                "render area `width` is 0",
            ))?
        }
        if attributes.render_area.height == 0 {
            Err(err!(
                "render area `height` is 0",
            ))?
        }
        let max_x = attributes.render_area.offset_x + attributes.render_area.width;
        let max_y = attributes.render_area.offset_y + attributes.render_area.height;
        let limits = &self.command_buffer.pool().device().gpu_info().limits;
        if max_x > limits.max_framebuffer_width() {
            Err(err!(
                "`offset_x + width` of `render_area` is greater than `max_framebuffer_width` {}",
                limits.max_framebuffer_width(),
            ))?
        }
        if max_y > limits.max_framebuffer_height() {
            Err(err!(
                "`offset_y + height` of `render_area` is greater than `max_framebuffer_height` {}",
                limits.max_framebuffer_height(),
            ))?
        }
        let mut state_cache = self.command_buffer.state_cache
            .take()
            .unwrap();
        let queue_family_index = self.command_buffer
            .pool()
            .queue()
            .family_index();
        let device = self.command_buffer
            .pool()
            .device();
        let mut pass_sample_count = attributes.depth_stencil_attachment
            .samples();
        let (min_layers, vk_layer_count, vk_view_mask) = match attributes.layers {
            RenderLayers::Count(count) => {
                if count.get() > device
                    .gpu_info()
                    .limits.max_framebuffer_layers()
                {
                    Err(err!(
                        "`RenderLayers:Count` is greater than maximum supported layers `{}`",
                        device.gpu_info()
                            .limits.max_framebuffer_layers(),
                    ))?
                }
                (count.get(), count.get(), 0)
            },
            RenderLayers::Mask(mask) => {
                if !device
                    .is_feature_enabled(vk_11::multiview::NAME)
                {
                    Err(err!(
                        "`layers` is `RenderLayers::Mask`, but the `vk_11::multiview` feature is not enabled",
                    ))?
                }
                let msb = 32 - mask.leading_zeros();
                if msb >= device
                    .gpu_info()
                    .limits.max_multiview_count()
                {
                    Err(err!(
                        "the index of the most signifcant bit of `RenderLayers::Mask` is {}",
                        format_args!("not less than `max_multiview_count` {}",
                            device
                            .gpu_info()
                            .limits.max_multiview_count()
                        ),
                    ))?
                }
                (msb + 1, 0, mask.get())
            },
        };
        let (depth_attachment, stencil_attachment, width, height, layers) = attributes.depth_stencil_attachment
            .to_attachments(&mut state_cache, queue_family_index, &self.command_buffer.tmp_alloc);
        if max_x > width {
            Err(err!(
                "`offset_x + width` of `render_area` is greater than depth/stencil attachment width",
            ))?
        }
        if max_y > height {
            Err(err!(
                "`offset_y + height` of `render_area` is greater than depth/stencil attachment height",
            ))?
        }
        if layers < min_layers {
            Err(err!(
                "depth/stencil attachment has less than the minimum amount of layers (`{min_layers}`) for this pass"
            ))?
        }
        let mut color_attachments = FixedVec32::with_capacity_in(
            attributes.color_attachments.len() as u32,
            alloc
        ).describe_err("allocation with `alloc` failed")?;
        for (i, attachment) in attributes.color_attachments.iter().enumerate() {
            let att_sample_count = attachment.image_view
                .image().samples();
            let pass = *pass_sample_count.get_or_insert(att_sample_count);
            if att_sample_count != pass {
                Err(err!(
                    "color attachment at index `{i}` has a different sample count from other attachments",
                ))?
            }
            let (att, width, height, layers) = attachment.as_attachment(
                &mut state_cache,
                queue_family_index,
                &self.command_buffer.tmp_alloc,
            );
            if max_x > width {
                Err(err!(
                    "`offset_x + width` of `render_area` is greater than color attachment width at index `{i}`",
                ))?
            }
            if max_y > height {
                Err(err!(
                    "`offset_y + height` of `render_area` is greater than color attachment height at index `{i}`",
                ))?
            }
            if layers < min_layers {
                Err(err!(
                    "color attachment at index `{i}` has less than the minimum amount of layers (`{min_layers}`) for this pass"
                ))?
            }
            color_attachments.push(att);
        }
        let rendering_info = vk::RenderingInfo {
            render_area: vk::Rect2D {
                offset: vk::Offset2D {
                    x: attributes.render_area.offset_x as i32,
                    y: attributes.render_area.offset_y as i32,
                },
                extent: vk::Extent2D {
                    width: attributes.render_area.width,
                    height: attributes.render_area.height,
                },
            },
            layer_count: vk_layer_count,
            view_mask: vk_view_mask,
            ..Default::default()
        }.color_attachments(&color_attachments)
        .depth_attachment(depth_attachment.as_ref())
        .stencil_attachment(stencil_attachment.as_ref());
        unsafe {
            device
                .functions()
                .cmd_begin_rendering(
                    self.command_buffer.handle(),
                    &rendering_info
                );
        }
        if let Some(tag) = &attributes.tag {
            log::trace!("begun `render_pass` `{tag}`");
        }
        self.command_buffer.state_cache = Some(state_cache);
        Ok(ActiveRenderPass {
            tag: attributes.tag,
            layers: attributes.layers,
            color_attachments: attributes.color_attachments
                .iter()
                .copied()
                .collect_in(alloc)
                .describe_err("allocation with `alloc` failed")?,
            depth_stencil_attachment: attributes.depth_stencil_attachment,
            recorder: self,
            bound_pipeline: BoundPipeline::None,
            render_area: attributes.render_area,
            binding_strides: FixedVec32::new_in(alloc),
        })
    }
}

/// Specifies a vertex buffer binding.
#[derive(Clone, Copy)]
pub struct VertexBufferBinding<'a> {
    /// The binding number in the pipeline.
    ///
    /// # Valid usage
    /// - There **must** exist a binding with this binding number in [`pipeline_state::VertexInput`].
    pub binding: u32,
    /// The source buffer where the vertex attributes are pulled from.
    pub buffer: &'a Buffer,
    /// The offset into the beginning of the vertex attributes in [`buffer`].
    ///
    /// # Valid usage
    /// - This **must** be less than the size of [`buffer`].
    ///
    /// [`buffer`]: Self::buffer
    pub offset: DeviceSize,
    /// The range of buffer data from which the vertex attributes are pulled from.
    ///
    /// A `None` value specifies a range from [`offset`] to the end of [`buffer`].
    ///
    /// # Valid usage
    /// If this is `Some`:
    ///     - it + [`offset`] **must** be less than or equal to the size of [`buffer`].
    ///
    /// [`buffer`]: Self::buffer
    /// [`offset`]: Self::offset
    pub size: Option<NonZeroDeviceSize>,
    /// An optional stride specfying how many bytes there are between consecutive ranges of vertex
    /// buffer attributes.
    ///
    /// If this is `None` and the pipeline was created with [`vertex_input_binding_stride_dynamic`]
    /// set to `true`, the stride is pulled from the initial state of the pipeline.
    ///
    /// # Valid usage
    /// - If this is `Some`:
    ///     - the pipeline **must** have been created with [`vertex_input_binding_stride_dynamic`]
    ///       set to `true`, and
    ///     - it **must** be less than [`max_vertex_input_binding_stride`].
    ///
    /// [`max_vertex_input_binding_stride`]: GpuLimits::max_vertex_input_binding_stride
    /// [`vertex_input_binding_stride_dynamic`]: VertexPipelineAttributes::vertex_input_binding_stride_dynamic
    pub stride: Option<NonZeroDeviceSize>,
}

impl<'a, 'b, 'buffer> ActiveRenderPass<'a, 'b, 'buffer> {

    /// Finishes recording the pass.
    #[inline]
    pub fn finish(self) {}
}

impl<'a, 'b, 'buffer> Drop for ActiveRenderPass<'a, 'b, 'buffer> {

    #[inline]
    fn drop(&mut self) {
        unsafe {
            let handle = self.recorder.command_buffer.handle();
            if let Some(tag) = self.tag {
                log::trace!("ending `render_pass` `{tag}`");
            }
            self.recorder
                .command_buffer
                .pool()
                .device()
                .functions()
                .cmd_end_rendering(handle);
        }
    }
}

impl<'a, 'b, 'buffer> ActiveRenderPass<'a, 'b, 'buffer> {

    /// Binds a [`VertexPipeline`] to the command buffer.
    pub fn bind_vertex_pipeline(
        &mut self,
        pipeline: &'b VertexPipeline,
    ) -> Result<(), Error> {
        let alloc = *self.color_attachments.allocator();
        let color_formats = pipeline.color_formats();
        if color_formats.len() != self.color_attachments.len() as usize {
            Err(err!(
                "mismatched color attachment count: pipeline has `{}` attachments, but render pass has `{}` attachments",
                color_formats.len(),
                self.color_attachments.len(),
            ))?
        }
        for (i, (a, b)) in self
            .color_attachments
            .iter()
            .map(|attachment| attachment.image_view.format())
            .zip(color_formats.iter().copied())
            .enumerate()
        {
            if a != b {
                Err(err!(
                    "mismatched color format at index `{i}`: pipeline format is `{b}`, but render pass format is `{a}`"
                ))?
            }
        }
        let depth_format = pipeline.depth_format();
        let stencil_format = pipeline.stencil_format();
        match self.depth_stencil_attachment.inner {
            DepthStencilInternal::None => {},
            DepthStencilInternal::Depth { image_view, .. } => {
                if depth_format != image_view.format() {
                    Err(err!(
                        "the depth attachment format of the render pass is `{}`, but pipeline depth format is `{}`",
                        image_view.format(),
                        depth_format,
                    ))?
                }
            },
            DepthStencilInternal::Stencil { image_view, .. } => {
                if stencil_format != image_view.format() {
                    Err(err!(
                        "the stencil attachment format of the render pass is `{}`, but pipeline stencil format is `{}`",
                        image_view.format(),
                        stencil_format,
                    ))?
                }
            },
            DepthStencilInternal::DepthStencil { image_view, .. } => {
                let format = image_view.format();
                if depth_format != format {
                    Err(err!(
                        "the depth attachment format of the render pass is `{}`, but pipeline depth format is `{}`",
                        image_view.format(),
                        depth_format,
                    ))?
                }
                if stencil_format != format {
                    Err(err!(
                        "the stencil attachment format of the render pass is `{}`, but pipeline stencil format is `{}`",
                        image_view.format(),
                        stencil_format,
                    ))?
                }
            },
        }
        if let Some(view_mask) = pipeline.view_mask() {
            if let RenderLayers::Mask(pass_mask) = self.layers {
                if view_mask != pass_mask {
                    Err(err!(
                        "pipeline view mask `{view_mask}` is not equal to render pass view mask `{pass_mask}`",
                    ))?
                }
            } else {
                Err(err!(
                    "pipeline view mask is `{view_mask}`, but render pass view mask is `0`",
                ))?
            }
        } else if let RenderLayers::Mask(pass_mask) = self.layers {
            Err(err!(
                "pipeline view mask is `0`, but render pass view mask is `{pass_mask}`",
            ))?
        }
        let command_buffer = &*self.recorder.command_buffer;
        let device = command_buffer.device();
        let handle = command_buffer.handle();
        unsafe {
            device.functions()
                .cmd_bind_pipeline(
                    handle,
                    vk::PipelineBindPoint::GRAPHICS,
                    pipeline.handle(),
                );
            pipeline.initial_state()
                .cmd_set_initial(
                    command_buffer,
                    pipeline.dynamic_state(),
                    alloc,
                );
            let render_area = self.render_area;
            device.functions()
                .cmd_set_viewport_with_count(
                    command_buffer.handle(),
                    &[vk::Viewport {
                        x: render_area.offset_x as f32,
                        y: render_area.offset_y as f32,
                        width: render_area.width as f32,
                        height: render_area.height as f32,
                        min_depth: 0.0,
                        max_depth: 1.0,
                    }]
                );
            device.functions()
                .cmd_set_scissor_with_count(
                    command_buffer.handle(),
                    &[vk::Rect2D {
                        offset: vk::Offset2D {
                            x: render_area.offset_x as i32,
                            y: render_area.offset_y as i32,
                        },
                        extent: vk::Extent2D {
                            width: render_area.width,
                            height: render_area.height,
                        },
                    }]
                );
        }
        self.binding_strides = pipeline
            .initial_state()
            .vertex_input
            .bindings
            .iter()
            .map(|b| (b.binding, b.stride))
            .collect_in(*self.color_attachments.allocator())
            .unwrap();
        self.recorder.command_buffer.bound_vertex_pipelines.push(pipeline.clone());
        self.bound_pipeline = BoundPipeline::vertex(pipeline, alloc);
        Ok(())
    }

    /// Binds a [`MeshPipeline`] to the command buffer.
    pub fn bind_mesh_pipeline(
        &mut self,
        pipeline: &'b MeshPipeline,
    ) -> Result<(), Error> {
        let alloc = *self.color_attachments.allocator();
        let color_formats = pipeline.color_formats();
        if color_formats.len() != self.color_attachments.len() as usize {
            Err(err!(
                "mismatched color attachment count: pipeline has `{}` attachments, but render pass has `{}` attachments",
                color_formats.len(),
                self.color_attachments.len(),
            ))?
        }
        for (i, (a, b)) in self
            .color_attachments
            .iter()
            .map(|attachment| attachment.image_view.format())
            .zip(color_formats.iter().copied())
            .enumerate()
        {
            if a != b {
                Err(err!(
                    "mismatched color format at index `{i}`: pipeline format is `{b}`, but render pass format is `{a}`"
                ))?
            }
        }
        let depth_format = pipeline.depth_format();
        let stencil_format = pipeline.stencil_format();
        match self.depth_stencil_attachment.inner {
            DepthStencilInternal::None => {},
            DepthStencilInternal::Depth { image_view, .. } => {
                if depth_format != image_view.format() {
                    Err(err!(
                        "the depth attachment format of the render pass is `{}`, but pipeline depth format is `{}`",
                        image_view.format(),
                        depth_format,
                    ))?
                }
            },
            DepthStencilInternal::Stencil { image_view, .. } => {
                if stencil_format != image_view.format() {
                    Err(err!(
                        "the stencil attachment format of the render pass is `{}`, but pipeline stencil format is `{}`",
                        image_view.format(),
                        stencil_format,
                    ))?
                }
            },
            DepthStencilInternal::DepthStencil { image_view, .. } => {
                let format = image_view.format();
                if depth_format != format {
                    Err(err!(
                        "the depth attachment format of the render pass is `{}`, but pipeline depth format is `{}`",
                        image_view.format(),
                        depth_format,
                    ))?
                }
                if stencil_format != format {
                    Err(err!(
                        "the stencil attachment format of the render pass is `{}`, but pipeline stencil format is `{}`",
                        image_view.format(),
                        stencil_format,
                    ))?
                }
            },
        }
        if let Some(view_mask) = pipeline.view_mask() {
            if let RenderLayers::Mask(pass_mask) = self.layers {
                if view_mask != pass_mask {
                    Err(err!(
                        "pipeline view mask `{view_mask}` is not equal to render pass view mask `{pass_mask}`",
                    ))?
                }
            } else {
                Err(err!(
                    "pipeline view mask is `{view_mask}`, but render pass view mask is `0`",
                ))?
            }
        } else if let RenderLayers::Mask(pass_mask) = self.layers {
            Err(err!(
                "pipeline view mask is `0`, but render pass view mask is `{pass_mask}`",
            ))?
        }
        let command_buffer = &*self.recorder.command_buffer;
        let device = command_buffer.device();
        let handle = command_buffer.handle();
        unsafe {
            device.functions()
                .cmd_bind_pipeline(
                    handle,
                    vk::PipelineBindPoint::GRAPHICS,
                    pipeline.handle(),
                );
            pipeline.initial_state()
                .cmd_set_initial(
                    command_buffer,
                    pipeline.dynamic_state(),
                    alloc,
                );
            let render_area = self.render_area;
            device.functions()
                .cmd_set_viewport_with_count(
                    command_buffer.handle(),
                    &[vk::Viewport {
                        x: render_area.offset_x as f32,
                        y: render_area.offset_y as f32,
                        width: render_area.width as f32,
                        height: render_area.height as f32,
                        min_depth: 0.0,
                        max_depth: 1.0,
                    }]
                );
            device.functions()
                .cmd_set_scissor_with_count(
                    command_buffer.handle(),
                    &[vk::Rect2D {
                        offset: vk::Offset2D {
                            x: render_area.offset_x as i32,
                            y: render_area.offset_y as i32,
                        },
                        extent: vk::Extent2D {
                            width: render_area.width,
                            height: render_area.height,
                        },
                    }]
                );
        }
        self.binding_strides = FixedVec32::new_in(alloc);
        self.recorder.command_buffer.bound_mesh_pipelines.push(pipeline.clone());
        self.bound_pipeline = BoundPipeline::mesh(pipeline, alloc);
        Ok(())
    }

    /// Returns [`GeneralPipelineCommands`], which **can** be used to bind shader resources.
    pub fn pipeline_commands(&mut self) -> GeneralPipelineCommands<'_, 'b> {
        GeneralPipelineCommands {
            commands: self,
        }
    }

    /// Binds an index buffer.
    ///
    /// # Valid usage
    /// - There **must** be a currently bound pipeline and the pipeline **must** be a
    ///   [`VertexPipeline`].
    /// - `offset` **must** be less than the size of `buffer`.
    /// - If `index_type` is [`IndexType::U8`], the [`vk_14::index_type_uint8`] feature **must** be
    ///   enabled.
    pub fn bind_index_buffer(
        &mut self,
        buffer: &Buffer,
        offset: DeviceSize,
        index_type: IndexType,
    ) -> Result<(), Error> {
        if !matches!(self.bound_pipeline, BoundPipeline::Vertex { .. }) {
            Err(err!(
                ""
            ))?
        }
        if offset >= buffer.size() {
            Err(err!(
                "`offset` `{offset}` is not less than the buffer size `{}`",
                buffer.size(),
            ))?
        }
        let device = self.recorder.command_buffer.device();
        match index_type {
            IndexType::U16 => {
                if !(buffer.memory().offset + offset).is_multiple_of(2) {
                    Err(err!(
                        "the address of the memory backing `buffer` + `offset` is not a multiple of index size `2`",
                    ))?
                }
            },
            IndexType::U32 => {
                if !(buffer.memory().offset + offset).is_multiple_of(4) {
                    Err(err!(
                        "the address of the memory backing `buffer` + `offset` is not a multiple of index size `4`",
                    ))?
                }
            },
            IndexType::U8 => if !device.is_feature_enabled(vk_14::index_type_uint8::NAME)
            {
                Err(err!(
                    "index type `U8` used, but the `vk_14::index_type_uint8` feature is not enabled"
                ))?
            },
        }
        if !buffer
            .usage()
            .contains(BufferUsages::INDEX_BUFFER)
        {
            Err(err!(
                "`buffer` was not created with the `INDEX_BUFFER` usage",
            ))?
        }
        unsafe {
            device.functions()
                .cmd_bind_index_buffer(
                    self.recorder.command_buffer.handle(),
                    buffer.handle(),
                    offset,
                    index_type.into(),
                );
        }
        let queue_family_index = self.recorder.command_buffer
            .pool()
            .queue().family_index();
        self.recorder.command_buffer
            .state_cache.as_mut()
            .unwrap()
            .insert_buffer(
                buffer.clone(),
                BufferState {
                    queue_family_index,
                    stage: vk::PipelineStageFlags2::INDEX_INPUT,
                    access: vk::AccessFlags2::INDEX_READ,
                }
            );
        let BoundPipeline::Vertex { bound_index_buffer, .. } = &mut self.bound_pipeline else {
            unsafe { core::hint::unreachable_unchecked() }
        };
        *bound_index_buffer = true;
        Ok(())
    }

    /// Binds a vertex buffer to the command buffer.
    ///
    /// # Valid usage
    /// - A [`VertexPipeline`] **must** be currently bound.
    /// - Each binding number specified in the current [`VertexInput`] pipeline state **must** be
    ///   included in `bindings`.
    ///
    /// [`VertexInput`]: pipeline_state::VertexInput
    pub fn bind_vertex_buffers(
        &mut self,
        bindings: &[VertexBufferBinding],
    ) -> Result<(), Error> {
        let device = self
            .recorder
            .command_buffer
            .device().clone();
        device
            .use_tmp_alloc(|alloc| {
                if !matches!(self.bound_pipeline, BoundPipeline::Vertex { .. }) {
                    Err(err!(
                        "vertex pipeline not bound"
                    ))?
                }
                let queue_family_index = self
                    .command_buffer()
                    .pool()
                    .queue()
                    .family_index();
                if bindings.len() != self.binding_strides.len() as usize {
                    Err(err!(
                        "missing bindings in `bindings`: `bindings.len()` is `{}`, but `VertexInput` state binding count is `{}`",
                        bindings.len(),
                        self.binding_strides.len(),
                    ))?
                }
                let mut bindings: FixedVec32<_, _> = bindings
                    .iter()
                    .copied()
                    .collect_in(alloc)
                    .unwrap();
                bindings.sort_by_key(|b| b.binding);
                let mut iter = bindings
                    .iter()
                    .peekable();
                while iter.len() != 0 {
                    let remaining = iter.len() as u32;
                    let mut handles = FixedVec32::with_capacity_in(
                        remaining,
                        alloc,
                    ).unwrap();
                    let mut offsets = FixedVec32::with_capacity_in(
                        remaining,
                        alloc,
                    ).unwrap();
                    let mut sizes = FixedVec32::with_capacity_in(
                        remaining,
                        alloc,
                    ).unwrap();
                    let mut strides =
                        unsafe {
                            self.bound_pipeline
                            .ctx_mut().unwrap_unchecked()
                        }.inner
                        .is_dynamic_and(|d| d
                            .is_state_dynamic(DynamicState::VertexInputBindingStride)
                        ).then(|| FixedVec32::with_capacity_in(
                            remaining,
                            alloc
                        ).unwrap());
                    let mut push_binding = |binding: VertexBufferBinding| -> Result<(), Error> {
                        let stride = self.binding_strides
                            .iter()
                            .copied()
                            .find_map(|(b, stride)| (b == binding.binding).then_some(stride as DeviceSize))
                            .ok_or_else(|| err!(
                                "unknown binding number `{}`", binding.binding,
                            ))?;
                        if !binding.buffer
                            .usage()
                            .contains(BufferUsages::VERTEX_BUFFER)
                        {
                            Err(err!(
                                "the `buffer` of the binding `{}` doesn't have the `VERTEX_BUFFER` usage",
                                binding.binding,
                            ))?
                        }
                        let buf_size = binding.buffer.size();
                        if binding.offset >= buf_size {
                            Err(err!(
                                "the `offset` `{}` of binding `{}` is not less than the size of the buffer `{}`",
                                binding.offset, binding.binding, buf_size,
                            ))?
                        }
                        let size =
                            if let Some(size) = binding.size {
                                if binding.offset + size.get() > buf_size {
                                    Err(err!(
                                        "the `offset` `{}` + `size` `{}` of binding `{}` is grater than the {} {}",
                                        binding.offset, size, binding.binding, "size of the buffer", buf_size,
                                    ))?
                                }
                                size.get()
                            } else {
                                binding.buffer.size() - binding.offset
                            };
                        if let Some(stride) = binding.stride {
                            if let Some(strides) = &mut strides {
                                strides.push(stride.get());
                            } else {
                                Err(err!(
                                    "a `stride` is specified for binding at index `{}`, but the pipeline was not created with {}",
                                    binding.binding,
                                    "the `VertexInputBindingStride` dynamic state",
                                ))?
                            }
                        } else if let Some(strides) = &mut strides {
                            strides.push(stride);
                        }
                        handles.push(binding.buffer.handle());
                        offsets.push(binding.offset);
                        sizes.push(size);
                        unsafe { self.recorder
                            .command_buffer
                            .state_cache
                            .as_mut()
                            .unwrap_unchecked()
                        }.insert_buffer(
                            binding.buffer.clone(),
                            BufferState {
                                queue_family_index,
                                stage: vk::PipelineStageFlags2::VERTEX_ATTRIBUTE_INPUT,
                                access: vk::AccessFlags2::VERTEX_ATTRIBUTE_READ,
                            }
                        );
                        Ok(())
                    };
                    let first = iter.next().unwrap();
                    let mut prev = first;
                    while let Some(peek) = iter.peek()
                        && peek.binding == first.binding + 1
                    {
                        push_binding(*prev)?;
                        prev = iter.next().unwrap();
                    }
                    push_binding(*prev)?;
                    unsafe {
                        device
                            .functions()
                            .cmd_bind_vertex_buffers2(
                                self.recorder.command_buffer.handle(),
                                first.binding,
                                &handles,
                                &offsets,
                                Some(&sizes),
                                strides.as_deref()
                            );
                    }
                }
                let BoundPipeline::Vertex { bound_vertex_buffers, .. } = &mut self.bound_pipeline else {
                    unsafe { core::hint::unreachable_unchecked() }
                };
                *bound_vertex_buffers = true;
                Ok(())
            })
    }

    /// Issues a draw call.
    ///
    /// # Parameters
    /// - `vertex_count`: how many vertices to draw.
    /// - `instance_count`: how many instances to draw.
    /// - `first_vertex`: the index of the first vertex to draw.
    /// - `first_instance`: the instance ID of the first instance to draw.
    ///
    /// # Valid usage
    /// - Vertex buffers **must** have been bound with [`bind_vertex_buffers`].
    /// - A vertex pipeline **must** have been bound with [`bind_vertex_pipeline`].
    /// - All bindings in all sets of the current [`PipelineLayout`] **must** have been bound.
    /// - If any vertex attribute instance rate divisor in the current [`VertexInput`] pipeline
    ///   state is not `1` and [`supports_non_zero_first_instance`] is `false`, `first_instance`
    ///   **must** be zero.
    ///
    /// [`bind_vertex_buffers`]: Self::bind_vertex_buffers
    /// [`bind_vertex_pipeline`]: Self::bind_vertex_pipeline
    /// [`VertexInput`]: pipeline_state::VertexInput
    /// [`supports_non_zero_first_instance`]:
    /// vk_14::vertex_attribute_instance_rate_divisor::Properties::supports_non_zero_first_instance
    pub fn draw(
        &self,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    ) -> Result<(), Error> {
        let BoundPipeline::Vertex { ctx, descriptor_status, bound_vertex_buffers, .. }
            = &self.bound_pipeline
        else {
            Err(err!(
                "vertex pipeline not bound"
            ))?
        };
        if !*bound_vertex_buffers {
            Err(err!(
                "attempting to `draw` without binding vertex buffers"
            ))?
        }
        if ctx.deny_non_zero_first_instance
            && first_instance != 0
        {
            Err(err!(
                "non-zero first instance is not allowed, but `first_instance` is `{first_instance}`",
            ))?
        }
        if let Some((set_index, binding)) = descriptor_status.iter()
            .enumerate_u32()
            .find_map(|(set_index, status)| status
                .iter()
                .find_map(|s| (!s.is_bound).then_some((set_index, s.binding))
            ))
        {
            Err(err!(
                "no resource bound in binding `{}` in set `{}`",
                binding, set_index,
            ))?
        }
        let command_buffer = self.recorder
            .command_buffer
            .handle();
        let device = self
            .recorder
            .command_buffer
            .device();
        unsafe {
            device.functions()
                .cmd_draw(
                    command_buffer,
                    vertex_count,
                    instance_count, 
                    first_vertex,
                    first_instance,
                );
        }
        Ok(())
    }

    /// Issues an indexed draw call.
    /// 
    /// # Parameters
    /// - `index_count`: how many vertices to draw.
    /// - `instance_count`: how many instances to draw.
    /// - `first_vertex`: the base index within the index buffer.
    /// - `vertex_offset`: the value added to the vertex index before indexing into vertex buffers.
    /// - `first_instance`: the instance ID of the first instance to draw.
    ///
    /// # Valid usage
    /// - Vertex buffers **must** have been bound with [`bind_vertex_buffers`].
    /// - An index buffer **must** have been bound with [`bind_index_buffer`].
    /// - A vertex pipeline **must** have been bound with [`bind_vertex_pipeline`].
    /// - All bindings in all sets of the current [`PipelineLayout`] **must** have been bound.
    /// - If any vertex attribute instance rate divisor in the current [`VertexInput`] pipeline
    ///   state is not `1` and [`supports_non_zero_first_instance`] is `false`, `first_instance`
    ///   **must** be zero.
    ///
    /// [`bind_vertex_buffers`]: Self::bind_vertex_buffers
    /// [`bind_index_buffer`]: Self::bind_index_buffer
    /// [`bind_vertex_pipeline`]: Self::bind_vertex_pipeline
    /// [`VertexInput`]: pipeline_state::VertexInput
    /// [`supports_non_zero_first_instance`]:
    /// vk_14::vertex_attribute_instance_rate_divisor::Properties::supports_non_zero_first_instance
    pub fn draw_indexed(
        &self,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) -> Result<(), Error> {
        let BoundPipeline::Vertex { ctx, descriptor_status, bound_vertex_buffers, bound_index_buffer, .. }
            = &self.bound_pipeline
        else {
            Err(err!(
                "vertex pipeline not bound"
            ))?
        };
        if !*bound_vertex_buffers {
            Err(err!(
                "attempting to `draw_indexed` without binding vertex buffers"
            ))?
        }
        if !*bound_index_buffer {
            Err(err!(
                "attempting to `draw_indexed` without binding an index buffer"
            ))?
        }
        if ctx.deny_non_zero_first_instance
            && first_instance != 0
        {
            Err(err!(
                "non-zero first instance is not allowed, but `first_instance` is `{first_instance}`",
            ))?
        }
        if let Some((set_index, binding)) = descriptor_status.iter()
            .enumerate_u32()
            .find_map(|(set_index, status)| status
                .iter()
                .find_map(|s| (!s.is_bound).then_some((set_index, s.binding))
            ))
        {
            Err(err!(
                "no resource bound in binding `{}` in set `{}`",
                binding, set_index,
            ))?
        }
        let command_buffer = self.recorder
            .command_buffer
            .handle();
        let device = self
            .recorder
            .command_buffer
            .device();
        unsafe {
            device.functions()
                .cmd_draw_indexed(
                    command_buffer,
                    index_count,
                    instance_count,
                    first_index,
                    vertex_offset,
                    first_instance
                );
        }
        Ok(())
    }

    /// Draws mesh tasks using a [`MeshPipeline`].
    ///
    /// # Valid usage
    /// - A [`MeshPipeline`] **must** be currently bound.
    /// - All bindings in all sets of the current [`PipelineLayout`] **must** have been bound.
    pub fn draw_mesh_tasks(
        &self,
        group_count_x: u32,
        group_count_y: u32,
        group_count_z: u32,
    ) -> Result<(), Error> {
        let BoundPipeline::Mesh { pipeline, descriptor_status, .. }
            = &self.bound_pipeline
        else {
            Err(err!(
                "mesh pipeline not bound"
            ))?
        };
        let PipelineLayoutTypeInner::Mesh { task, .. } = pipeline
            .layout()
            .ty().inner()
        else {
            unreachable!()
        };
        let has_task = task.is_some();
        if let Some((set_index, binding)) = descriptor_status.iter()
            .enumerate_u32()
            .find_map(|(set_index, status)| status
                .iter()
                .find_map(|s| (!s.is_bound).then_some((set_index, s.binding))
            ))
        {
            Err(err!(
                "no resource bound in binding `{}` in set `{}`",
                binding, set_index,
            ))?
        }
        let command_buffer = self.recorder
            .command_buffer
            .handle();
        let device = self
            .recorder
            .command_buffer
            .device();
        let feature = device
            .get_feature(vk_ext::mesh_shader::NAME)
            .unwrap();
        let ([x, y, z], total_count) = if has_task {
            (feature.0.max_task_work_group_count, feature.0.max_task_work_group_total_count) 
        } else {
            (feature.0.max_mesh_work_group_count, feature.0.max_mesh_work_group_total_count) 
        };
        if x < group_count_x {
            Err(err!(
                "`group_count_x` `{group_count_x}` is greater than the maximum count `{x}`",
            ))?
        }
        if y < group_count_y {
            Err(err!(
                "`group_count_y` `{group_count_y}` is greater than the maximum count `{y}`",
            ))?
        }
        if z < group_count_z {
            Err(err!(
                "`group_count_z` `{group_count_z}` is greater than the maximum count `{z}`",
            ))?
        }
        if group_count_x * group_count_y * group_count_z > total_count {
            Err(err!(
                "the product of group counts is greater than the maximum total count `{total_count}`",
            ))?
        }
        unsafe {
            feature.1.get(device)
                .cmd_draw_mesh_tasks(
                    command_buffer,
                    group_count_x, group_count_y, group_count_z
                );
        }
        Ok(())
    }

    fn set_state_dynamic(
        &mut self,
        state: impl PipelineStateObject,
    ) -> Result<(), Error> {
        let ctx = self.bound_pipeline
            .ctx_mut()
            .ok_or_else(|| err!("no pipeline bound"))?;
        let command_buffer = &self.recorder.command_buffer;
        state.check_validity(command_buffer.device(), ctx)?;
        unsafe {
            state.cmd_set_dynamic(
                command_buffer.device(),
                command_buffer,
                self.allocator(),
            );
        }
        Ok(())
    }
    
    /// Sets the [`CullMode`] pipeline state dynamically.
    ///
    /// # Valid usage
    /// - A pipeline **must** be bound.
    /// - The pipeline **must** have been created with a dynamic [`CullMode`] state.
    ///
    /// [`CullMode`]: pipeline_state::CullMode
    pub fn set_cull_mode(
        &mut self,
        mode: CullMode,
    ) -> Result<(), Error> {
        self.set_state_dynamic(pipeline_state::CullMode {
            mode,
        })
    }

    /// Sets the [`StencilOp`] pipeline state dynamically.
    ///
    /// # Valid usage
    /// - A pipeline **must** be bound.
    /// - The pipeline **must** have been created with a dynamic [`StencilOp`] state.
    ///
    /// [`StencilOp`]: pipeline_state::StencilOp
    pub fn set_stencil_op_state(
        &mut self,
        front: Option<StencilOpState>,
        back: Option<StencilOpState>
    ) -> Result<(), Error> {
        self.set_state_dynamic(pipeline_state::StencilOp {
            front,
            back,
        })
    }
}

impl<'a, 'b, 'buffer> PipelineCommands<'b> for ActiveRenderPass<'a, 'b, 'buffer> {

    fn allocator(&self) -> &'b dyn Allocator {
        *self.color_attachments.allocator()
    }

    fn pipeline_layout(&self) -> Option<&PipelineLayout> {
        match &self.bound_pipeline {
            BoundPipeline::Vertex { pipeline, .. } => {
                Some(pipeline.layout())
            },
            BoundPipeline::Mesh { pipeline, .. } => {
                Some(pipeline.layout())
            },
            BoundPipeline::None => None,
        }
    }

    fn bind_point(&self) -> vk::PipelineBindPoint {
        vk::PipelineBindPoint::GRAPHICS
    }

    fn command_buffer(&self) -> &CommandBuffer {
        self.recorder.command_buffer
    }

    fn command_buffer_mut(&mut self) -> &mut CommandBuffer {
        self.recorder.command_buffer
    }

    fn descriptor_status_mut(&mut self) -> &mut [DescriptorSetStatus<'b>] {
        match &mut self.bound_pipeline {
            BoundPipeline::Vertex { descriptor_status, ..}
            | BoundPipeline::Mesh { descriptor_status, ..} =>
                descriptor_status,
            BoundPipeline::None => 
                panic!("invalid usage of `PipelineCommands`")
        }
    }
}
