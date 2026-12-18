use core::{
    time::Duration,
    alloc::AllocError,
    mem::DropGuard,
};

use tuhka::vk;

use crate::*;

use sync::Arc;

use mem::arena::Arena;
use mem::conditional::True;
use mem::alloc_vec::{FixedVec32, DynVec32};

struct ImageRangeStates {
    states: DynVec32<(ImageState, vk::ImageSubresourceRange), Arc<Arena<True>>>,
}

#[derive(Default)]
pub(super) struct ResourceStateCache {
    images: IndexMap<Image, ImageRangeStates>,
    buffers: IndexMap<Buffer, BufferState>,
    pub samplers: HashSet<Sampler>,
    pub image_views: HashSet<ImageView>,
}

impl ResourceStateCache {

    /// Inserts an image range and state to this cache.
    ///
    /// # Safety
    /// `range` **must** be a valid range for `image'. The validity of `range` is not checked at
    /// any point.
    #[inline]
    pub unsafe fn insert_image(
        &mut self,
        image: Image,
        state: ImageState,
        range: vk::ImageSubresourceRange,
        alloc: &Arc<Arena<True>>
    ) {
        self.images
            .entry(image)
            .and_modify(|ranges| {
                ranges.states.push((state, range));
            }).or_insert_with(|| {
                let mut s = ImageRangeStates { states: DynVec32::with_capacity_in(4, alloc.clone()).unwrap() };
                s.states.push((state, range));
                s
            });
    }

    #[inline]
    pub fn insert_buffer(
        &mut self,
        buffer: Buffer,
        state: BufferState,
    ) {
        self.buffers
            .entry(buffer)
            .and_modify(|old_state| {
                *old_state = BufferState {
                    queue_family_index: state.queue_family_index,
                    stage: old_state.stage | state.stage,
                    access: old_state.access | state.access,
                }
            }).or_insert(state);
    }

    unsafe fn pipeline_barriers<A: Allocator>(
        &mut self,
        poll_id: u64,
        command_buffer: vk::CommandBuffer,
        additional_cap: u32,
        allocator: A,
    ) -> Result<FixedVec32<(vk::Semaphore, u64), A>, Error> {
        let mut signal_semaphores = FixedVec32::with_capacity_in(
            self.images.len() as u32
            + self.buffers.len() as u32
            + additional_cap,
            allocator,
        ).map_err(|_| Error::new(Some(AllocError), "allocation failed"))?;
        for (image, ranges) in &self.images {
            let mut scoped = unsafe {
                image.scoped(poll_id, command_buffer)
            };
            for &(state, range) in &ranges.states {
                unsafe {
                    scoped.bitor_state(
                        state,
                        range
                    )?;
                }
            }
            if let Some(s) = scoped.signal_semaphore {
                signal_semaphores.push(s);
            }
        }
        for (buffer, state) in &self.buffers {
            let mut scoped = unsafe {
                buffer.scoped(poll_id, command_buffer)
            };
            scoped.set_state(*state);
            if let Some(s) = scoped.signal_semaphore {
                signal_semaphores.push(s);
            }
        }
        Ok(signal_semaphores)
    }

    #[inline]
    unsafe fn reset(&mut self) {
        self.images.clear();
        self.buffers.clear();
        self.samplers.clear();
        self.image_views.clear();
    }
}

/// A command buffer handle.
pub struct CommandBuffer {
    pub(super) pool: CommandPool,
    tag: Option<CompactStr>,
    pub(super) signal_sync_scope: vk::PipelineStageFlags2,
    primary: vk::CommandBuffer,
    secondary: vk::CommandBuffer,
    index: u32,
    semaphore_handle: vk::Semaphore,
    pub(super) semaphore_value: u64,
    binary_semaphore: Option<vk::Semaphore>,
    pub(super) state_cache: Option<ResourceStateCache>,
    pub(super) is_executable: bool,
    pub(super) bound_vertex_pipelines: Vec<VertexPipeline>,
    pub(super) bound_mesh_pipelines: Vec<MeshPipeline>,
    pub(super) bound_compute_pipelines: Vec<ComputePipeline>,
    pub(super) descriptor_sets: Vec<DescriptorSet>,
    pub(super) tmp_alloc: FrameAlloc,
    is_polled: bool,
}

impl CommandBuffer {

    #[inline]
    pub(super) unsafe fn new(
        pool: CommandPool, 
        primary: vk::CommandBuffer,
        secondary: vk::CommandBuffer,
        index: u32,
    ) -> Self {
        let mut semaphore_type = vk::SemaphoreTypeCreateInfo
            ::default()
            .semaphore_type(vk::SemaphoreType::TIMELINE);
        let semaphore_handle = pool.device().use_allocation_callbacks(|cb| unsafe {
            pool.device()
                .functions()
                .create_semaphore(
                    &vk::SemaphoreCreateInfo::default()
                        .push_next(&mut semaphore_type),
                    cb,
                )
        }).expect("`vkCreateSemaphore` failed");
        Self {
            pool,
            tag: None,
            signal_sync_scope: vk::PipelineStageFlags2::empty(),
            primary,
            secondary,
            index,
            semaphore_handle,
            semaphore_value: 0,
            binary_semaphore: None,
            is_executable: false,
            is_polled: false,
            state_cache: Some(default()),
            bound_vertex_pipelines: vec![],
            bound_mesh_pipelines: vec![],
            bound_compute_pipelines: vec![],
            descriptor_sets: vec![],
            tmp_alloc: Arena::with_fallback(1 << 18)
                .unwrap()
                .arced(),
        }
    }

    /// Assigns a debug tag for this command buffer.
    #[inline]
    pub fn with_tag(mut self, tag: &str) -> Self {
        self.tag = Some(tag.into());
        self
    }

    #[inline]
    pub(crate) fn with_binary_semaphore(mut self) -> Self {
        let handle = self.pool().device().use_allocation_callbacks(|cb| unsafe { self.pool()
            .device()
            .functions()
            .create_semaphore(
                &vk::SemaphoreCreateInfo::default(),
                cb,
            ).expect("`vkCreateSemaphore` failed")
        });
        self.binary_semaphore = Some(handle);
        self
    }

    #[inline]
    pub(crate) fn exchange_binary_semaphore(&mut self) -> Option<vk::Semaphore> {
        let old = self.binary_semaphore.take();
        let handle = self.pool().device().use_allocation_callbacks(|cb| unsafe { self.pool()
            .device()
            .functions()
            .create_semaphore(
                &vk::SemaphoreCreateInfo::default(),
                cb,
            ).expect("`vkCreateSemaphore` failed")
        });
        self.binary_semaphore = Some(handle);
        old
    }

    #[inline]
    pub(crate) fn get_binary_semaphore(&self) -> Option<vk::Semaphore> {
        self.binary_semaphore
    }

    /// Returns the tag assigned to this command buffer with [`Self::with_tag`].
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    /// Returns the [`CommandPool`] which allocated this command buffer.
    #[inline]
    pub fn pool(&self) -> &CommandPool {
        &self.pool
    }

    /// Returns the [`Device`] of the [`CommandPool`] used to allocate this command buffer.
    #[inline]
    pub fn device(&self) -> &Device {
        self.pool().device()
    }

    #[inline]
    pub(crate) fn handle(&self) -> vk::CommandBuffer {
        self.secondary
    }

    /// Blocks the thread waiting for the command buffer to be unused and resets the command buffer.
    ///
    /// If the command buffer was successfully reset this returns `Ok(true)`, or
    /// if `timeout` was reached this returns `Ok(false)`. Otherwise returns an [`Err`].
    fn wait_and_reset(&mut self, timeout: Duration) -> Result<bool, Error> {
        if !self.is_executable {
            self.is_polled = false;
            return Ok(true)
        }
        unsafe {
            let res = self.pool
                .device()
                .functions()
                .wait_semaphores(
                    &vk::SemaphoreWaitInfo::default()
                        .semaphores(&[self.semaphore_handle])
                        .values(&[self.semaphore_value]),
                    timeout.as_nanos() as u64,
                ).describe_err("`vkWaitSemaphores` failed")?;
            if res != vk::Result::SUCCESS {
                return Ok(false)
            }
            self.pool
                .device()
                .functions()
                .reset_command_buffer(
                    self.primary,
                    vk::CommandBufferResetFlags::RELEASE_RESOURCES
                ).expect("`vkResetCommandBuffer` failed");
            self.pool
                .device()
                .functions()
                .reset_command_buffer(
                    self.secondary,
                    vk::CommandBufferResetFlags::RELEASE_RESOURCES
                ).expect("`vkResetCommandBuffer` failed");
            self.is_executable = false;
            self.is_polled = false;
            self.signal_sync_scope = vk::PipelineStageFlags2::empty();
            self.state_cache
                .as_mut().unwrap()
                .reset();
            self.bound_vertex_pipelines.clear();
            self.bound_mesh_pipelines.clear();
            self.bound_compute_pipelines.clear();
            self.descriptor_sets.clear();
            self.tmp_alloc.clear();
            Ok(true)
        }
    }

    /// Records commands with the given closure `f`.
    ///
    /// This will block the current thread until the command buffer can be safely reused. If this
    /// was not passed to [`Device::poll`] after a previous recording, this may halt the thread
    /// completely.
    ///
    /// # Parameters
    /// - `timeout`: a timeout used for waiting for the command buffer to be unused.
    /// - `f`: the closure used to record commands. It takes a single argument
    ///   [`CommandBufferRecorder`], which can be used to call commands with command buffer.
    pub fn record(
        &mut self,
        timeout: Duration,
    ) -> Result<CommandBufferRecorder<'_>, Error>
    {
        if !self.wait_and_reset(timeout)? {
            Err(err!(
                "`timeout` reached while waiting for the command buffer",
            ))?
        }
        unsafe {
            Ok(CommandBufferRecorder::new(self))
        }
    }

    pub(crate) fn poll<'a>(
        &'a mut self,
        poll_id: u64,
        allocator: &'a dyn Allocator,
    ) -> Result<CommandBufferPollResult<'a>, Error>
    {
        if !self.is_executable {
            Err(err!(
                "`CommandBuffer` is not in the executable state",
            ))?
        }
        if self.is_polled {
            Err(err!(
                "`CommandBuffer` has already been polled",
            ))?
        }
        self.is_polled = true;
        let device = self.pool.device();
        let queue_family_index = self.pool().queue().family_index();
        let cache = self.state_cache.as_mut().unwrap();
        unsafe {
            device
                .functions()
                .begin_command_buffer(
                    self.primary,
                    &vk::CommandBufferBeginInfo {
                        flags: vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT,
                        ..Default::default()
                    }
                ).expect("`vkBeginCommandBuffer` failed");
            let _end_guard = DropGuard::new(
                (device, self.primary),
                |(device, handle)| {
                    device
                        .functions()
                        .end_command_buffer(handle)
                        .expect("`vkEndCommandBuffer` failed");
                }
            );
            for set in &self.descriptor_sets {
                for buffer in set.buffers() {
                    cache.insert_buffer(
                        buffer.buffer.clone(),
                        BufferState {
                            queue_family_index,
                            stage: buffer.stage,
                            access: buffer.access
                        },
                    );
                }
                for image in set.images() {
                    cache.insert_image(
                        image.view.image().clone(),
                        ImageState {
                            queue_family_index,
                            stage: image.stage,
                            access: image.access,
                            layout: image.layout,
                        },
                        image.view.subresource_range(),
                        &self.tmp_alloc,
                    );
                }
            }
            let mut signal_semaphores = cache.pipeline_barriers(
                poll_id,
                self.primary,
                1 + self.binary_semaphore.is_some() as u32,
                allocator,
            )?;
            device.functions()
                .cmd_execute_commands(
                    self.primary,
                    &[self.secondary],
                );
            let mut wait_semaphores = FixedVec32::with_capacity_in(
                signal_semaphores.len(),
                allocator,
            ).describe_err("allocation with `alloc` failed")?;
            wait_semaphores.extend(signal_semaphores
                .iter()
                .copied()
                .map(|(s, v)| (s, v - 1 ))
            );
            signal_semaphores.push((self.semaphore_handle, self.semaphore_value));
            if let Some(bin) = self.binary_semaphore {
                signal_semaphores.push((bin, 0));
            }
            Ok(CommandBufferPollResult {
                command_buffer: self.primary,
                wait_scope: vk::PipelineStageFlags2::TOP_OF_PIPE, 
                signal_scope: self.signal_sync_scope,
                wait_semaphores,
                signal_semaphores,
            })
        }
    }
}

pub(crate) struct CommandBufferPollResult<'a> {
    pub command_buffer: vk::CommandBuffer,
    pub wait_scope: vk::PipelineStageFlags2,
    pub signal_scope: vk::PipelineStageFlags2,
    pub wait_semaphores: FixedVec32<(vk::Semaphore, u64), &'a dyn Allocator>,
    pub signal_semaphores: FixedVec32<(vk::Semaphore, u64), &'a dyn Allocator>,
}

impl Drop for CommandBuffer {

    fn drop(&mut self) {
        if !self.wait_and_reset(Duration::from_secs_f32(2.0)).ok()
            .is_some_and(|s| s)
        {
            unsafe {
                self.pool.device()
                    .functions()
                    .device_wait_idle().expect("GPU hang");
                self.pool
                    .device()
                    .functions()
                    .reset_command_buffer(
                        self.primary,
                        vk::CommandBufferResetFlags::RELEASE_RESOURCES
                    ).expect("`vkResetCommandBuffer` failed");
                self.pool
                    .device()
                    .functions()
                    .reset_command_buffer(
                        self.secondary,
                        vk::CommandBufferResetFlags::RELEASE_RESOURCES
                    ).expect("`vkResetCommandBuffer` failed");
            }
        }
        self.pool.device().use_allocation_callbacks(|cb| unsafe {
            self.pool.unuse_command_buffer(self.index);
            self.pool.device()
                .functions()
                .destroy_semaphore(
                    self.semaphore_handle,
                    cb,
                );
            if let Some(semaphore) = self.binary_semaphore {
                self.pool.device()
                    .functions()
                    .destroy_semaphore(
                        semaphore,
                        cb,
                    );
            }
        });
        if let Some(tag) = &self.tag {
            log::trace!("destroyed `CommandBuffer` `{tag}`");
        }
    }
}

pub(super) type FrameAlloc = Arc<Arena<True>>;
