use std::{
    time::Duration,
    alloc::Global,
};

use core::mem::DropGuard;

use bytemuck::{ByteEq, ByteHash, NoUninit, CheckedBitPattern};

use tuhka::vk;

use crate::*;

use mem::{vec32, alloc_vec::{Vec32}};

use sync::{Arc, Mutex};

pub use vk::ColorSpaceKHR as ColorSpace;

/// A swapchain image view acquired by [`Swapchain::acquire_next_image`], which is presented to the
/// [`Surface`] of the swapchain when it is dropped.
pub struct SwapchainImageView<'a, 'b> {
    view: ImageView,
    image_index: u32,
    swapchain: &'a Swapchain<'b>,
    alloc: &'a dyn Allocator,
    timeout: Duration,
}

impl<'a, 'b> SwapchainImageView<'a, 'b> {

    /// Returns the extent of the image.
    #[inline]
    pub fn extent(&self) -> ImageExtent {
        self.view.image().extent()
    }

    /// Returns the format of the image view.
    #[inline]
    pub fn format(&self) -> Format {
        self.view.format()
    }
}

impl HasImageView for SwapchainImageView<'_, '_> {
 
    #[inline]
    fn handle(&self) -> ImageViewHandle<'_> {
        ImageViewHandle::from_ref(&self.view)
    }
}

/// A result of [`Swapchain::acquire_next_image`].
pub enum AcquireImageResult<'a, 'b> {
    /// The image was acquired successfully.
    Ok(SwapchainImageView<'a, 'b>),
    /// The image was acquired, but the swapchain is in a suboptimal state and **should** be
    /// recreated.
    Suboptimal(SwapchainImageView<'a, 'b>),
    /// The swapchain failed to acquire the next image because a timeout was reached.
    Timeout(Duration),
    /// The swapchain failed to acquire the next image, because the swapchain is out of date.
    OutOfDate,
    /// The swapchain's extent is zero and can't be used until the extent is greater than zero.
    Minimized,
}

/// The format of a [`Surface`].
#[repr(C)]
#[derive(Clone, Copy, NoUninit, CheckedBitPattern, ByteEq, ByteHash)]
pub struct SurfaceFormat {
    /// The [`Format`] of the surface.
    pub format: Format,
    /// The color space of the surface.
    pub color_space: ColorSpace,
}

struct Fence {
    device: Device,
    handle: vk::Fence,
}

impl Fence {

    #[inline]
    pub fn new(device: Device) -> Self {
        Self {
            handle: device.use_allocation_callbacks(|cb| unsafe {
                device.functions()
                    .create_fence(
                        &vk::FenceCreateInfo::default(),
                        cb,
                    )
            }).expect("`vkCreateFence` failed"),
            device,
        } 
    }
}

impl Drop for Fence {

    #[inline]
    fn drop(&mut self) {
        self.device.use_allocation_callbacks(|cb| unsafe {
            self.device
                .functions()
                .destroy_fence( 
                    self.handle,
                    cb,
                );
        })
    }
}

struct OldSwapchain {
    swapchain: vk::SwapchainKHR,
    semaphores: smallvec::SmallVec<[vk::Semaphore; 8]>,
    image_count: u32,
    frame_counter: u32,
}

struct State {
    handle: Option<vk::SwapchainKHR>,
    image_views: Vec32<ImageView>,
    in_flight_fences: Vec32<Fence>,
    command_buffers: Vec32<CommandBuffer>,
    old_swapchains: Vec32<OldSwapchain>,
    frame_index: u32,
    width: u32,
    height: u32,
    desired_image_count: u32,
    error: Option<Error>,
    minimized: bool,
    image_active: bool,
}

struct Inner<'a> {
    tag: Option<CompactStr>,
    surface: Surface<'a>,
    device: Device,
    state: Mutex<State>,
    command_pool: CommandPool,
}

impl Drop for Inner<'_> {

    fn drop(&mut self) {
        let state = self.state.get_mut();
        let swapchain_functions = self.device
            .get_feature(vk_khr::swapchain::NAME)
            .unwrap()
            .get(&self.device);
        unsafe {
            self.device.functions()
                .device_wait_idle().ok();
        }
        self.device.use_allocation_callbacks(|cb| unsafe {
            for swapchain in state.old_swapchains
                .iter()
                .map(|sc| {
                    for &semaphore in &sc.semaphores {
                        self.device
                            .functions()
                            .destroy_semaphore(semaphore, cb);
                    }
                    sc.swapchain
                })
                .chain(state.handle.take())
            {
                swapchain_functions.destroy_swapchain(
                    swapchain,
                    cb,
                )
            }
        });
        state.old_swapchains.clear();
        state.image_views.clear();
        if let Some(tag) = &self.tag {
            log::trace!("destroyed `Swapchain` `{tag}`");
        }
    }
}

/// Specifies parameters for [`Swapchain::update`].
pub struct PresentParameters<'a> {
    /// The current width of the window [surface] is created for.
    ///
    /// [surface]: Swapchain::surface
    pub window_width: u32,
    /// The current height of the window [surface] is created for.
    ///
    /// [surface]: Swapchain::surface
    pub window_height: u32,
    /// How many in-flight frames are desired.
    pub desired_image_count: u32,
    /// When this is set to `true`, obstructed pixels of the [surface] **may** be left unrendered.
    /// Fragment shaders may not execute for these pixels, and thus any side effects they would have
    /// had will also not occur.
    ///
    /// [surface]: Swapchain::surface
    pub clip: bool,
    /// A user-defined closure used for selecting the surface format when the swapchain is created.
    ///
    /// The returned value is the index of the surface format in the argument slice. If the index is
    /// out of bounds, the swapchain creation will panic.
    pub select_surface_format: &'a mut dyn FnMut(&[SurfaceFormat]) -> usize,
    /// A user-defined closure selecting a [`CompositeAlphaBit`] from supported
    /// [`CompositeAlphaFlags`].
    ///
    /// If the selected bit is not contained in the argument bitmask, the swapchain creation will
    /// fail.
    pub select_composite_alpha: &'a mut dyn FnMut(CompositeAlphaFlags) -> CompositeAlphaBit,
}

/// A Vulkan swapchain.
///
/// To create a swapchain, use [`Device::create_swapchain`].
#[derive(Clone)]
pub struct Swapchain<'a> {
    inner: Arc<Inner<'a>>,
}

impl<'a> Swapchain<'a> {

    pub(crate) fn new(
        tag: Option<&str>,
        surface: Surface<'a>,
        device: Device,
        present_queue: DeviceQueue,
    ) -> Result<Self, Error> {
        if surface.instance().id() != device.instance().id() {
            panic!("`surface` instance id is not the same as `self` instance id")
        }
        if let Some(tag) = tag {
            log::trace!("validating `Swapchain` `{tag}`");
        }
        if !device.is_feature_enabled(vk_khr::swapchain::NAME)
        {
            Err(err!(
                "attempting to create `Swapchain` when the `vk_khr::swapchain` feature is not enabled",
            ))?
        }
        let command_pool = device.create_command_pool(None, present_queue)
            .describe_err("failed to create command pool")?;
        if unsafe {
            surface.instance()
                .surface_functions().unwrap()
                .get_physical_device_surface_support(
                    device.gpu_info().handle,
                    command_pool.queue().family_index(),
                    surface.handle()
                )
        }.ok().is_none_or(|supported| !supported)
        {
            Err(err!(
                "queues in queue family index `{}` cannot be used for presentation",
                command_pool.queue().family_index(),
            ))?
        }
        if let Some(tag) = tag {
            log::trace!("created `Swapchain` `{tag}`");
        }
        Ok(Self {
            inner: Inner {
                tag: tag.map(Into::into),
                surface,
                device,
                state: Mutex::new(State {
                    handle: None,
                    image_views: vec32![],
                    in_flight_fences: vec32![],
                    command_buffers: vec32![],
                    frame_index: 0,
                    width: 0,
                    height: 0,
                    desired_image_count: 1,
                    error: None,
                    image_active: false,
                    old_swapchains: vec32![],
                    minimized: false,
                }),
                command_pool,
            }.arced()
        })
    }

    /// Gets the tag assigned to this swapchain.
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        self.inner.tag.as_deref()
    }

    /// Gets the [`Surface`] used to create this swapchain.
    #[inline]
    pub fn surface(&self) -> &Surface<'a> {
        &self.inner.surface
    }

    /// Gets the [`Device`] used to create this swapchain.
    #[inline]
    pub fn device(&self) -> &Device {
        &self.inner.device
    }

    fn create_swapchain(
        &self,
        params: &mut PresentParameters<'_>,
    ) -> Result<(), Error> {
        let mut lock = self.inner.state.lock();
        if params.window_width == 0
            || params.window_height == 0
        {
            lock.minimized = true;
            return Ok(())
        }
        lock.minimized = false;
        if lock.image_active {
            Err(err!(
                "`Swapchain::configure` called while an acquired image is active",
            ))?
        }
        if let Some(tag) = self.tag() {
            log::trace!("validating `Swapchain` {tag}");
        }
        let surface = self.surface();
        let surface_functions = surface
            .instance()
            .surface_functions()
            .unwrap();
        let swapchain_functions = self.device()
            .get_feature(vk_khr::swapchain::NAME)
            .unwrap()
            .get(self.device());
        let old_swapchain = lock.handle
            .take()
            .unwrap_or(vk::SwapchainKHR::null());
        let old_image_count = lock.image_views.len();
        lock.image_views.clear();
        let physical_device = self.device().gpu_info().handle;
        let capabilities = unsafe { surface_functions
            .get_physical_device_surface_capabilities(
                physical_device,
                surface.handle()
            )
        }.describe_err(||
            if let Some(tag) = self.surface().tag() {
                format!("failed to get GPU surface capabilities from `Surface` {tag}")
            } else {
                "failed to get GPU surface capabilities".to_string()
            }
        )?;
        let present_modes = unsafe {
            let len = surface_functions.get_physical_device_surface_present_modes_len(
                physical_device,
                surface.handle(),
            ).describe_err(
                if let Some(tag) = self.surface().tag() {
                    format!("failed to get GPU surface present modes from `Surface` {tag}")
                } else {
                    "failed to get GPU surface present modes".to_string()
                }
            )?.0;
            let mut present_modes = Vec32::with_exact_capacity(len);
            present_modes.set_len(len);
            surface_functions.get_physical_device_surface_present_modes(
                physical_device,
                surface.handle(),
                &mut present_modes,
            ).unwrap();
            present_modes
        };
        let present_mode = present_modes
            .iter()
            .copied()
            .find(|&mode| mode == vk::PresentModeKHR::MAILBOX_KHR)
            .unwrap_or(vk::PresentModeKHR::FIFO_KHR);

        let image_count = lock.desired_image_count
            .clamp(
                capabilities.min_image_count,
                if capabilities.max_image_count == 0 {
                    capabilities.min_image_count
                } else {
                    capabilities.max_image_count
                }
            );
        let surface_formats = unsafe {
            let len = surface_functions.get_physical_device_surface_formats_len(
                physical_device,
                surface.handle(),
            ).describe_err(
                if let Some(tag) = self.tag() {
                    format!("failed to get GPU surface present modes from `Surface` {tag}")
                } else {
                    "failed to get GPU surface present modes".to_string()
                })?.0;
            let mut formats = Vec32::with_exact_capacity(len);
            formats.set_len(len);
            surface_functions.get_physical_device_surface_formats(
                physical_device,
                surface.handle(),
                &mut formats,
            ).unwrap();
            formats
        };
        let surface_format = surface_formats[
            (params.select_surface_format)(bytemuck::checked::cast_slice(&surface_formats))
        ];
        let format: Format = bytemuck::checked::cast(surface_format.format);
        let colors_space = surface_format.color_space;
        let width = params.window_width.clamp(
            capabilities.min_image_extent.width,
            capabilities.max_image_extent.width,
        );
        let height = params.window_height.clamp(
            capabilities.min_image_extent.height,
            capabilities.max_image_extent.height,
        );
        let composite_alpha = (params.select_composite_alpha)(
            CompositeAlphaFlags::from_bits_retain(capabilities.supported_composite_alpha.as_raw())
        );
        let vk_composite_alpha: vk::CompositeAlphaFlagsKHR = composite_alpha.into();
        if !capabilities.supported_composite_alpha.contains(vk_composite_alpha) {
            Err(err!(
                "selected `CompositeAlphaBit` {composite_alpha:?} is not supported on this surface",
            ))?
        }
        if let Some(tag) = self.tag() {
            log::trace!("selected min image count `{image_count}` for `Swapchain` `{tag}`");
            log::trace!("selected present mode `{present_mode}` for `Swapchain` `{tag}`");
            log::trace!("selected image format `{format}` in color space `{colors_space}` for `Swapchain` {tag}");
            log::trace!("selected image width `{width}` for `Swapchain` `{tag}`");
            log::trace!("selected image height `{height}` for `Swapchain` `{tag}`");
            log::trace!("selected composite alpha `{composite_alpha:?}` for `Swapchain` `{tag}`");
        }
        if !capabilities.supported_usage_flags.contains(vk::ImageUsageFlags::COLOR_ATTACHMENT) {
            Err(err!(
                "can't use swapchain's images as a color attachment",
            ))?
        }
        let create_info = vk::SwapchainCreateInfoKHR::default()
            .surface(surface.handle())
            .min_image_count(image_count)
            .image_format(format.into())
            .image_color_space(colors_space)
            .image_extent(vk::Extent2D::default().width(width).height(height))
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(capabilities.current_transform)
            .composite_alpha(vk_composite_alpha)
            .present_mode(present_mode)
            .clipped(params.clip)
            .old_swapchain(old_swapchain);
        let handle = self.device().use_allocation_callbacks(|cb| unsafe { swapchain_functions
            .create_swapchain(&create_info, cb)
        }.describe_err("`vkCreateSwapchainKHR` failed"))?;
        if !old_swapchain.is_null() {
            let semaphores = lock.command_buffers
                [0..old_image_count as usize]
                .iter_mut()
                .map(|command_buffer| command_buffer
                    .exchange_binary_semaphore()
                    .unwrap()
                ).collect();
            lock.old_swapchains.push(OldSwapchain {
                swapchain: old_swapchain,
                semaphores,
                image_count: old_image_count,
                frame_counter: 0,
            });
        }
        let guard = DropGuard::new(
            handle,
            |handle| unsafe {
                self.device().use_allocation_callbacks(|cb| {
                    swapchain_functions
                        .destroy_swapchain(
                            handle,
                            cb,
                        );
                })
            },
        );
        let image_handles = unsafe {
            let len = swapchain_functions
                .get_swapchain_images_len(handle)
                .describe_err("`vkGetGetSwapchainImagesKHR` failed")?.0;
            let mut images = Vec32::with_exact_capacity(len);
            images.set_len(len);
            swapchain_functions.get_swapchain_images(handle, &mut images).unwrap();
            images
        };
        let device = self.device();
        let image_views: Vec32<_> = image_handles
            .into_iter()
            .map(|handle| {
                let image = unsafe {
                    Image::from_swapchain_handle(
                        device.clone(),
                        handle,
                        format,
                        ImageExtent::default()
                            .width(width)
                            .height(height)
                    )
                };
                image.create_view(
                    ImageViewAttributes {
                        tag: None,
                        format: None,
                        dimensions: ImageViewDim::Dim2,
                        range: default(),
                        component_mapping: default(),
                    },
                    None,
                ).expect("failed to create swapchain image view")
            }).collect();
        if lock.in_flight_fences.len() < image_views.len() {
            lock.in_flight_fences.resize_with(
                image_views.len(),
                || Fence::new(device.clone()),
            );
        }
        if lock.command_buffers.len() < image_views.len() {
            lock.command_buffers.try_resize_with(
                image_views.len(),
                ||  self.inner.command_pool
                        .allocate_command_buffer()
                        .map(CommandBuffer::with_binary_semaphore)
            ).describe_err("failed to allocate command buffer")?
        }
        DropGuard::dismiss(guard);
        lock.handle = Some(handle);
        lock.image_views = image_views;
        lock.width = width;
        lock.height = height;
        lock.desired_image_count = params.desired_image_count;
        lock.frame_index = 0;
        Ok(())
    }

    /// Acquires the next image in the swapchain.
    ///
    /// # Valid usage
    /// - The swapchain **must** have been updated at least once with
    ///   [`Self::update`].
    pub fn acquire_next_image<'b>(
        &'b self,
        timeout: Duration,
        alloc: Option<&'b dyn Allocator>,
    ) -> Result<AcquireImageResult<'b, 'a>, Error>
    { 
        let mut lock = self.inner.state.lock();
        if lock.minimized {
            return Ok(AcquireImageResult::Minimized)
        }
        if lock.image_active {
            Err(err!(
                "attempting to acquire an image from `Swapchain` while another image is active",
            ))?
        }
        if let Some(error) = lock.error.take() {
            Err(error)?
        }
        let queue = self.inner.command_pool.queue();
        let device = self.device();
        let surface_functions = device
            .instance()
            .surface_functions()
            .unwrap();
        unsafe {
            let surface_support = surface_functions
                .get_physical_device_surface_support(
                    device.gpu_info().handle,
                    queue.family_index(),
                    self.surface().handle()
                ).describe_err("`vkGetPhysicalDeviceSurfaceSupportKHR` failed")?;
            if !surface_support {
                Err(err!(
                    "queue `{}` doesn't support swapchain presentation",
                    queue.tag(),
                ))?
            }
        }
        if lock.handle.is_none() {
            Err(err!(
                "`Swapchain` is not configured (`Swapchain::configure`)",
            ))?
        }
        let handle = lock.handle.unwrap();
        let fence = lock.in_flight_fences[lock.frame_index as usize].handle;
        let device = self.device();
        let swapchain_device = device
            .get_feature(vk_khr::swapchain::NAME)
            .unwrap().get(device);
        let timeout_nanos = timeout.as_nanos() as u64;
        unsafe { 
            let (index, suboptimal) = match swapchain_device
                .acquire_next_image(
                    handle,
                    timeout_nanos,
                    vk::Semaphore::null(),
                    fence,
                )
            {
                Ok((index, res)) => {
                    if res == vk::Result::SUBOPTIMAL_KHR {
                        (index, true)
                    } else if res == vk::Result::TIMEOUT {
                        return Ok(AcquireImageResult::Timeout(timeout))
                    } else if res != vk::Result::SUCCESS {
                        Err(Error::new(
                            Some(res),
                            "failed to acquire next image",
                        ))?
                    } else {
                        (index, false)
                    }
                },
                Err(err) => {
                    if err == vk::Result::ERROR_OUT_OF_DATE_KHR {
                        return Ok(AcquireImageResult::OutOfDate)
                    } else {
                        Err(Error::new(
                            Some(err),
                            "failed to acquire next image",
                        ))?
                    }
                },
            };
            let res = device.functions()
                .wait_for_fences(
                    &[fence],
                    true,
                    timeout.as_nanos() as u64,
                ).describe_err("failed to wait for fence")?;
            if res == vk::Result::TIMEOUT {
                Err(err!(
                    "timeout `{} seconds` reached when waiting for fences",
                    timeout.as_secs_f64(),
                ))?
            }
            device.functions()
                .reset_fences(&[fence]).ok();
            let view = lock.image_views[index as usize].clone();
            let view = SwapchainImageView {
                view,
                image_index: index,
                swapchain: self,
                alloc: alloc.unwrap_or(&Global),
                timeout,
            };
            lock.image_active = true;
            if suboptimal {
                Ok(AcquireImageResult::Suboptimal(view))
            } else {
                Ok(AcquireImageResult::Ok(view))
            }
        }
    }

    /// Updates the swapchain with [`PresentParameters`].
    #[inline]
    pub fn update(
        &self,
        present_parameters: &mut PresentParameters<'_>,
    ) -> Result<ImageExtent, Error> {
        self.create_swapchain(present_parameters)?;
        Ok(self.inner.state
            .lock().image_views
            .first()
            .map(|img| img.image().extent())
            .unwrap_or_default()
        )
    }

    /// Presents to the [`Surface`] of this swapchain.
    fn present(
        &self,
        view: &ImageView,
        image_index: u32,
        alloc: &dyn Allocator,
        timeout: Duration,
    ) -> Result<(), Error>
    {
        let command_pool = &self.inner.command_pool;
        let queue = command_pool.queue();
        let device = self.device();
        let mut lock = self.inner.state.lock();
        let lock = &mut *lock;
        let command_buffer = &mut lock
            .command_buffers[image_index as usize];
        let mut recorder = command_buffer.record(timeout)?;
        recorder.transition_image_state(
            view,
            ImageState {
                stage: vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
                access: vk::AccessFlags2::COLOR_ATTACHMENT_READ,
                layout: vk::ImageLayout::PRESENT_SRC_KHR,
                queue_family_index: queue.family_index(),
            },
        );
        recorder.finish();
        let _poll = device.poll([&mut *command_buffer], Some(alloc))?;
        lock.frame_index = (lock.frame_index + 1) % lock.in_flight_fences.len();
        let swapchain_functions = device
            .get_feature(vk_khr::swapchain::NAME)
            .unwrap()
            .get(device);
        let wait_semaphore = &[command_buffer.get_binary_semaphore().unwrap()];
        lock.old_swapchains.retain_mut(|sc| {
            if sc.frame_counter >= sc.image_count {
                device.use_allocation_callbacks(|cb| unsafe {
                    swapchain_functions.destroy_swapchain(sc.swapchain, cb);
                    for &semaphore in &sc.semaphores {
                        device.functions()
                            .destroy_semaphore(semaphore, cb);
                    }
                });
                false
            } else {
                sc.frame_counter += 1;
                true
            }
        });
        let swapchains = &[lock.handle.unwrap()];
        let image_indices = &[image_index];
        unsafe {
            match swapchain_functions
                .queue_present(
                    queue.handle(),
                    &vk::PresentInfoKHR::default()
                        .swapchains(swapchains)
                        .image_indices(image_indices)
                        .wait_semaphores(wait_semaphore)
                )
            {
                Ok(_) => {
                    Ok(())
                },
                Err(err) => {
                    if err == vk::Result::ERROR_OUT_OF_DATE_KHR {
                        Ok(())
                    } else {
                        Err(Error::new(
                            Some(err),
                            "failed to present"
                        ))
                    }
                }
            }
        }
    }
}

impl Drop for SwapchainImageView<'_, '_> {

    fn drop(&mut self) {
        if let Err(err) = self.swapchain.present(
            &self.view,
            self.image_index,
            self.alloc,
            self.timeout
        ) {
            self.swapchain.inner.state
                .lock()
                .error = Some(err);
        }
        self.swapchain.inner
            .state
            .lock().image_active = false;
    }
}
