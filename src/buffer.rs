mod map;

use std::alloc;

use core::{
    ptr::NonNull,
    mem::DropGuard,
    hash::{Hash, self},
    time::Duration,
    slice,
};

use tuhka::vk;

use crate::*;

use sync::atomic::{self, AtomicU64};
use sync::{Mutex, MutexGuard};

use mem::pack::{pack_alloc, pack_block};

pub use map::*;

#[derive(Clone, Copy)]
pub(crate) struct BufferState {
    pub queue_family_index: u32,
    pub stage: vk::PipelineStageFlags2,
    pub access: vk::AccessFlags2,
}

pub(crate) struct BufferScoped<'a> {
    buffer: &'a Buffer,
    state: Option<BufferState>,
    lock: MutexGuard<'a, BufferState>,
    command_buffer: vk::CommandBuffer,
    pub signal_semaphore: Option<(vk::Semaphore, u64)>,
}

impl<'a> BufferScoped<'a> {

    #[inline]
    pub fn set_state(
        &mut self,
        state: BufferState,
    ) {
        self.state = Some(state);
    }
}

impl<'a> Drop for BufferScoped<'a> {

    fn drop(&mut self) {
        unsafe {
            if let Some(state) = self.state {
                let lock = &mut *self.lock;
                let device = self.buffer.device().clone();
                let command_buffer = self.command_buffer;
                let memory_barrier = vk::BufferMemoryBarrier2 {
                    src_stage_mask: lock.stage,
                    src_access_mask: lock.access,
                    dst_stage_mask: state.stage,
                    dst_access_mask: state.access,
                    src_queue_family_index: lock.queue_family_index,
                    dst_queue_family_index: if lock.queue_family_index != vk::QUEUE_FAMILY_IGNORED {
                        state.queue_family_index
                    } else {
                        vk::QUEUE_FAMILY_IGNORED
                    },
                    buffer: self.buffer.handle(),
                    offset: 0,
                    size: self.buffer.size(),
                    ..Default::default()
                };
                device.functions()
                    .cmd_pipeline_barrier2(
                        command_buffer,
                        &vk::DependencyInfo::default()
                            .buffer_memory_barriers(&[memory_barrier])
                    );
                *lock = state;
            } 
        }
    }
}

/// Specifies parameters for [`Buffer`] creation.
///
/// This **can** be used to create a [`Buffer`] with [`Device::create_buffer`].
///
/// # Valid usage
/// The valid parameters of this structure is described in each field.
pub type BufferAttributes<'a> = attributes::BufferAttributes<&'a str>;

impl BufferAttributes<'_> {

    /// Calculates how much extra (CPU) memory the created [`Buffer`] will allocate.
    #[inline]
    pub fn calculate_allocation_size(&self) -> usize {
        size_of::<Inner>() + self.tag.map(|l| l.len()).unwrap_or_default()
    }
}

crate::__id!(
    /// A unique [`Buffer`] identifier.
    BufferId
);

struct Inner {
    device: Device,
    id: BufferId,
    handle: vk::Buffer,
    ref_count: AtomicU64,
    usage: BufferUsages,
    size: DeviceSize,
    memory: MemoryAllocation,
    pack_layout: alloc::Layout,
    semaphore_handle: vk::Semaphore,
    semaphore_value: AtomicU64,
    state: Mutex<BufferState>,
    last_poll_id: Mutex<u64>,
}

/// A GPU-accessible buffer.
///
/// To create a buffer, use [`Device::create_buffer`].
pub struct Buffer {
    tag: (Option<NonNull<u8>>, usize),
    inner: NonNull<Inner>,
    allocator: AnyAllocator,
}

unsafe impl Send for Buffer {}
unsafe impl Sync for Buffer {}

impl Buffer
{

    pub(crate) fn new(
        device: Device,
        attributes: BufferAttributes<'_>,
        allocator: AnyAllocator,
    ) -> Result<Self, Error>
    {
        if attributes.size < 1 ||
            attributes.size > device.gpu_info().limits.max_buffer_size()
        {
            Err(err!(
                "buffer `size` `{}` is not in the range `1..max_buffer_size` (`1..{}`)",
                attributes.size,
                device.gpu_info().limits.max_buffer_size(),
            ))?
        }
        let unknown_usage = attributes.usage.difference(BufferUsages::all());
        if attributes.usage.is_empty() {
            Err(err!(
                "`usage` is empty"
            ))?
        } else if !unknown_usage.is_empty() {
            Err(err!(
                "unknown buffer usage bits `{:b}` set",
                unknown_usage.bits(),
            ))?
        }
        let (usage, usage64) = if let Some(bits) = attributes.usage.as_32_bit() {
            (vk::BufferUsageFlags::from_raw(bits), None)
        } else {
            (
                vk::BufferUsageFlags::empty(),
                Some(vk::BufferUsageFlags2::from_raw(attributes.usage.as_64_bit()))
            )
        };
        let mut flags2_create_info = None;
        let mut create_info = vk::BufferCreateInfo::default()
            .size(attributes.size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        if let Some(usage) = usage64  {
            if !device.is_feature_enabled(vk_14::maintenance5::NAME) {
                Err(err!(
                    "`BufferUsages` doesn't fit in the 32-bit range, but the `vk_14::maintenance5` feature is not enabled",
                ))?
            }
            let info = flags2_create_info.insert(vk::BufferUsageFlags2CreateInfo
                ::default()
                .usage(usage)
            );
            create_info = create_info.push_next(info);
        }
        let handle = device.use_allocation_callbacks(|cb| unsafe {
            device.functions()
                .create_buffer(
                    &create_info,
                    cb,
                )
        }).describe_err("failed to create `VkBuffer`")?;
        let mut guard = DropGuard::new((&device, handle, None, None),
            |(device, handle, memory, semaphore)| unsafe {
                device.use_allocation_callbacks(|allocator| {
                    device.functions()
                        .destroy_buffer(
                            handle,
                            allocator
                        );
                    if let Some(semaphore) = semaphore {
                        device.functions()
                            .destroy_semaphore(
                                semaphore,
                                allocator
                            );
                    }
                });
                if let Some(mem) = memory {
                    device.deallocate_memory(mem);
                }
            }
        );
        let semaphore_handle = device.use_allocation_callbacks(|allocator| unsafe {
            let mut timeline_info = vk::SemaphoreTypeCreateInfo
                ::default()
                .semaphore_type(vk::SemaphoreType::TIMELINE);
            device.functions()
                .create_semaphore(
                    &vk::SemaphoreCreateInfo::default()
                        .push_next(&mut timeline_info),
                        allocator
                    )
        }).describe_err("failed to create `VkSemaphore`")?;
        guard.3 = Some(semaphore_handle);
        let memory_requirements = unsafe {
            device.functions()
                .get_buffer_memory_requirements(handle)
        };
        let memory_type_indices = attributes.memory_type
            .get_memory_type_indices(device.gpu_info());
        let memory = device.allocate_memory(
            memory_requirements.size,
            memory_requirements.alignment,
            &memory_type_indices
        ).describe_err("failed to allocate memory for buffer")?;
        guard.2 = Some(memory);
        unsafe {
            device.functions()
                .bind_buffer_memory(
                    handle,
                    memory.handle,
                    memory.offset
                ).describe_err("failed to bind buffer memory")?
        }
        let mut inner = NonNull::dangling();
        let mut tag_ptr = None;
        let mut tag_len = 0;
        let pack_allocation = if let Some(tag) = attributes.tag {
            tag_len = tag.len();
            let tag_ptr = tag_ptr.insert(NonNull::dangling());
            let allocation = pack_alloc(
                &allocator,
                [
                    pack_block(&mut inner, 1).unwrap(),
                    pack_block(tag_ptr, tag.len()).unwrap(),
                ]
            ).expect("allocation failed");
            unsafe {
                tag.as_ptr()
                    .copy_to_nonoverlapping(
                        tag_ptr.as_ptr(),
                        tag.len(),
                    );
            }
            allocation
        } else {
            pack_alloc(
                &allocator,
                [
                    pack_block(&mut inner, 1).unwrap(),
                ]
            ).expect("allocation failed")
        };
        assert!(pack_allocation.0.addr() == inner.addr());
        DropGuard::dismiss(guard);
        unsafe {
            inner.write(Inner {
                device,
                id: BufferId::next(),
                handle,
                ref_count: AtomicU64::new(1),
                memory,
                usage: attributes.usage,
                size: attributes.size,
                pack_layout: pack_allocation.1,
                semaphore_handle,
                semaphore_value: AtomicU64::new(0),
                state: Mutex::new(BufferState {
                    queue_family_index: vk::QUEUE_FAMILY_IGNORED,
                    stage: vk::PipelineStageFlags2::NONE,
                    access: vk::AccessFlags2::NONE,
                }),
                last_poll_id: Mutex::new(1),
            });
        }
        if let Some(tag) = attributes.tag {
            log::info!("created `Buffer` `{tag}`")
        }
        Ok(Self {
            inner,
            tag: (tag_ptr, tag_len),
            allocator,
        })
    }

    #[inline]
    unsafe fn inner(&self) -> &Inner {
        unsafe {
            self.inner.as_ref()
        }
    }

    /// Gets the [`Device`] used to create this buffer.
    #[inline]
    pub fn device(&self) -> &Device {
        unsafe {
            &self.inner.as_ref().device
        }
    }

    /// Gets the unique [`BufferId`] assigned to this buffer.
    #[inline]
    pub fn id(&self) -> BufferId {
        unsafe {
            self.inner.as_ref().id
        }
    }

    /// Gets the tag assigned to this buffer.
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        let tag_ptr = self.tag.0?;
        Some(unsafe {
            str::from_utf8_unchecked(
                slice::from_raw_parts(
                    tag_ptr.as_ptr(),
                    self.tag.1,
                )
            )
        })
    }

    /// Gets the size of this buffer, as specified in [`BufferAttributes::size`].
    #[inline]
    pub fn size(&self) -> DeviceSize {
        unsafe {
            self.inner
                .as_ref()
                .size
        }
    }

    /// Gets the usage of this buffer, as specified in [`BufferAttributes::usage`].
    #[inline]
    pub fn usage(&self) -> BufferUsages {
        unsafe {
            self.inner
                .as_ref()
                .usage
        }
    }

    #[inline]
    pub(crate) fn handle(&self) -> vk::Buffer {
        unsafe {
            self.inner
                .as_ref()
                .handle
        }
    }

    #[inline]
    pub(crate) fn memory(&self) -> &MemoryAllocation {
        unsafe {
            &self.inner
                .as_ref()
                .memory
        }
    }

    /// Gets the a device address of this buffer, which may be used in a shader to access the
    /// buffer's memory.
    ///
    /// # Valid usage
    /// The [`buffer_device_address`] feature **must** be enabled, and the buffer **must** have
    /// been created with the [`SHADER_DEVICE_ADDRESS`] usage.
    ///
    /// [`buffer_device_address`]: vk_12::buffer_device_address
    /// [`SHADER_DEVICE_ADDRESS`]: BufferUsages::SHADER_DEVICE_ADDRESS
    pub fn shader_device_address(&self) -> Result<ShaderDeviceAddress, Error> {
        todo!()
    }

    /// Maps the buffer and passes [`MappedBuffer`] to the given closure, unmapping the memory
    /// after.
    ///
    /// The closure is executed as soon as the buffer is not in use by the GPU and blocks the thread
    /// until then (or until `timeout` is reached).
    ///
    /// # Parameters
    /// - `map_mode`: A [`MapMode`] value specifying whether to read or write to the buffer.
    /// - `timeout`: A [`Duration`] value specifying how long to wait for availability.
    ///
    /// # Returns
    /// Returns `Ok(true)` if the mapping was successful and the closure was ran successfully, or
    /// `Ok(false)` if `timeout` was reached. Otherwise returns an `Err` if the closure failed,
    /// [validation failed] or a Vulkan error occurred.
    ///
    /// # Valid usage
    /// - The buffer memory backing **must** be mappable (e.g. by specifying `HostVisible*`
    ///   [`MemoryType`] during creation). It **may**  be mappable even with [`DeviceLocal`][1]
    ///   memory type, but you should **not** rely on that.
    ///
    /// [1]: MemoryType::DeviceLocal
    /// [validation failed]: Buffer#method.map#valid-usage
    #[inline]
    pub fn map<F>(
        &self,
        map_mode: MapMode,
        timeout: Duration,
        f: F
    ) -> Result<bool, Error>
        where
            F: FnOnce(MappedBuffer<'_>) -> Result<(), Error>
    {
        let device = self.device();
        let memory = self.memory();
        let inner = unsafe { self.inner() };
        let _state = inner.state.lock();
        if !device
            .gpu_info()
            .memory_properties
            .memory_types[memory.memory_type_index as usize]
            .property_flags.contains(vk::MemoryPropertyFlags::HOST_VISIBLE)
        {
            Err(err!(
                "`Buffer` `{}` is non-mappable",
                self.tag().unwrap_or("unnamed"),
            ))?
        }
        let res = unsafe { self
            .device()
            .functions()
            .wait_semaphores(
                &vk::SemaphoreWaitInfo::default()
                    .semaphores(&[inner.semaphore_handle])
                    .values(&[inner.semaphore_value.load(atomic::Ordering::Acquire)]),
                timeout.as_nanos() as u64,
            ).describe_err("`vkWaitSemaphores` failed")?
        };
        if res != vk::Result::SUCCESS {
            return Ok(false)
        }
        struct UnmapGuard<'a>(&'a Buffer);
        impl Drop for UnmapGuard<'_> {
            #[inline]
            fn drop(&mut self) {
                unsafe {
                    self.0.device().functions()
                        .unmap_memory(self.0.memory().handle);
                }
            }
        }
        match unsafe { self.device().functions()
            .map_memory(
                memory.handle,
                memory.offset,
                memory.size,
                default(),
            )
        } {
            Ok(ptr) => {
                let _guard = UnmapGuard(self);
                let memory_range = vk::MappedMemoryRange::default()
                    .memory(memory.handle)
                    .offset(memory.offset)
                    .size(memory.size);
                unsafe {
                    if let Err(err) = device
                        .functions()
                        .invalidate_mapped_memory_ranges(&[memory_range])
                    {
                        Err(Error::new(Some(err), "failed to invalidate memory ranges"))?
                    }
                }
                let mapped = MappedBuffer {
                    buffer: self,
                    ptr: NonNull::new(ptr).unwrap().cast(),
                    range: memory.size,
                    mode: map_mode,
                };
                f(mapped).unwrap();
                unsafe {
                    device
                        .functions()
                        .flush_mapped_memory_ranges(&[memory_range])
                        .unwrap()
                }
                Ok(true)
            },
            Err(err) => {
                Err(Error::new(Some(err), "failed to map `VkMemory`"))
            },
        }
    }

    pub(crate) unsafe fn scoped<'a>(
        &'a self,
        poll_id: u64,
        command_buffer: vk::CommandBuffer,
    ) -> BufferScoped<'a> {
        unsafe {
        let mut last_poll_id = self.inner().last_poll_id.lock();
        let mut signal_semaphore = None;
        if *last_poll_id != poll_id {
            if *last_poll_id < poll_id {
                *last_poll_id = poll_id;
            }
            signal_semaphore = Some((
                self.inner().semaphore_handle,
                self.inner().semaphore_value.fetch_add(
                    1, atomic::Ordering::Relaxed
                ) + 1,
            ));
        }
        BufferScoped {
            buffer: self,
            lock: self.inner().state.lock(),
            state: None,
            command_buffer,
            signal_semaphore,
        }
        }
    }
}

impl Clone for Buffer
{

    #[inline]
    fn clone(&self) -> Self {
        unsafe {
            self.inner.as_ref().ref_count
                .add(1, atomic::Ordering::AcqRel);
        }
        Self {
            inner: self.inner,
            tag: self.tag,
            allocator: self.allocator.clone(),
        }
    }
}

impl Drop for Buffer
{

    #[inline]
    fn drop(&mut self) {
        unsafe {
            let ref_count = self.inner.as_ref()
                .ref_count
                .fetch_sub(1, atomic::Ordering::AcqRel);
            if ref_count == 1 {
                self.device().use_allocation_callbacks(|cb| {
                    self.device()
                        .functions()
                        .destroy_buffer(
                            self.handle(),
                            cb,
                        );
                    self.device()
                        .functions()
                        .destroy_semaphore(
                            self.inner.as_ref()
                                .semaphore_handle,
                                cb
                            );
                });
                self.device()
                    .deallocate_memory(*self.memory());
                let pack_layout = self.inner.as_ref().pack_layout;
                self.inner.drop_in_place();
                if let Some(tag) = self.tag() {
                    log::info!("destroyed `Buffer` `{tag}`")
                }
                self.allocator
                    .deallocate(self.inner.cast(), pack_layout);
            }
        }
    }
}

impl Hash for Buffer {

    #[inline]
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.id().hash(state);
    }
}

impl PartialEq for Buffer {
    
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}

impl Eq for Buffer {}

/*
pub struct BufferViewAttributes {
    pub offset: DeviceSize,
}*/
