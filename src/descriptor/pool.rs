use core::{
    mem::DropGuard,
    num::NonZeroU32,
    ptr::NonNull,
    slice,
    alloc,
    cell::LazyCell,
};

use tuhka::vk;

use crate::*;
use sync::{Mutex, MutexGuard, atomic::{AtomicU64, self}};
use mem::alloc_vec::FixedVec32;
use mem::pack::{pack_alloc, pack_block};

/// Specifies how many descriptors of each [`DescriptorType`] to allocate in a [`DescriptorPool`].
#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DescriptorPoolSizes {
    /// Specifies how many descriptors of [`DescriptorType::Sampler`] to allocate.
    pub sampler: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::CombinedImageSampler`] to allocate.
    pub combined_image_sampler: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::SampledImage`] to allocate.
    pub sampled_image: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::StorageImage`] to allocate.
    pub storage_image: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::UniformTexelBuffer`] to allocate.
    pub uniform_texel_buffer: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::StorageTexelBuffer`] to allocate.
    pub storage_texel_buffer: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::UniformBuffer`] to allocate.
    pub uniform_buffer: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::StorageBuffer`] to allocate.
    pub storage_buffer: Option<NonZeroU32>,
    /// Specifies how many descriptors of [`DescriptorType::InlineUniformBlock`] to allocate, and
    /// how much total data to allocate for use in inline uniform blocks.
    ///
    /// This is specified as a `(max_descriptors, total_bytes)` tuple.
    ///
    /// # Valid usage
    /// If this is `Some`:
    ///     - the [`vk_13::inline_uniform_block`] feature **must** be enabled, and
    ///     - `total_bytes` **must** be a multiple of `4`.
    pub inline_uniform_block: Option<(NonZeroU32, NonZeroU32)>,
}

/// Specifies parameters for [`DescriptorPool`] creation.
///
/// This **can** be used to create an [`DescriptorPool`] with [`Device::create_descriptor_pool`].
pub type DescriptorPoolAttributes<'a> = attributes::DescriptorPoolAttributes<&'a str>;

impl DescriptorPoolAttributes<'_> {

    /// Calculates how much extra (CPU) memory the created [`DescriptorPool`] will allocate.
    #[inline]
    pub fn calculate_allocation_size(&self) -> usize {
        size_of::<Inner>() + self.tag.map(size_of_val).unwrap_or(0)
    }
}

/// A result returned by [`DescriptorPool::create_descriptor_set`] indicating whether allocating the
/// set was successful.
pub enum PoolAllocationResult {
    /// Indicates that the allocation was successful.
    Ok(DescriptorSet),
    /// Indicates that the pool is out of memory.
    OutOfPoolMemory,
    /// Indicates that the pool has enough memory for the set, but a sufficiently large block was
    /// not found due to fragmentation in the pool.
    Fragmented,
}

impl PoolAllocationResult {
    /// Turns `self` into a [`Result`] that's `Ok` only if a descriptor set was successfully
    /// allocated.
    #[inline]
    pub fn result(self) -> Result<DescriptorSet, Error> {
        match self {
            Self::Ok(set) => Ok(set),
            Self::OutOfPoolMemory => Err(err!(
                "the descriptor pool is out of memory",
            )),
            Self::Fragmented => Err(err!(
                "failed to allocate descriptor set due to fragmentation",
            )),
        }
    }
}

struct Inner {
    device: Device,
    handle: Mutex<vk::DescriptorPool>,
    ref_count: AtomicU64,
    attributes: attributes::DescriptorPoolAttributes<NonNull<[u8]>>,
    pack_layout: alloc::Layout,
}

/// A descriptor pool, which **can** be used to create [descriptor sets].
///
/// [descriptor sets]: DescriptorSet
pub struct DescriptorPool {
    inner: NonNull<Inner>,
    alloc: AnyAllocator,
}

unsafe impl Send for DescriptorPool {}
unsafe impl Sync for DescriptorPool {}

impl DescriptorPool {

    pub(crate) fn new(
        device: Device,
        attributes: DescriptorPoolAttributes<'_>,
        alloc: AnyAllocator,
        tmp_alloc: &dyn Allocator,
    ) -> Result<Self, Error> {
        let mut pool_sizes = FixedVec32::with_capacity_in(
            DescriptorType::VARIANT_COUNT as u32,
            tmp_alloc
        ).unwrap();
        if let Some(count) = attributes.pool_sizes.sampler {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::SAMPLER,
                descriptor_count: count.get(),
            });
        }
        if let Some(count) = attributes.pool_sizes.combined_image_sampler {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                descriptor_count: count.get(),
            });
        }
        if let Some(count) = attributes.pool_sizes.sampled_image {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::SAMPLED_IMAGE,
                descriptor_count: count.get(),
            });
        }
        if let Some(count) = attributes.pool_sizes.storage_image {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::STORAGE_IMAGE,
                descriptor_count: count.get(),
            });
        }
        if let Some(count) = attributes.pool_sizes.uniform_texel_buffer {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_TEXEL_BUFFER,
                descriptor_count: count.get(),
            });
        }
        if let Some(count) = attributes.pool_sizes.storage_texel_buffer {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::STORAGE_TEXEL_BUFFER,
                descriptor_count: count.get(),
            });
        }
        if let Some(count) = attributes.pool_sizes.uniform_buffer {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_BUFFER,
                descriptor_count: count.get(),
            });
        }
        if let Some(count) = attributes.pool_sizes.storage_buffer {
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::STORAGE_BUFFER,
                descriptor_count: count.get(),
            });
        }
        let mut inline_uniform_block_info = None;
        if let Some((max_descriptors, total_bytes)) = attributes.pool_sizes.inline_uniform_block {
            if !device.is_feature_enabled(vk_13::inline_uniform_block::NAME) {
                Err(err!(
                    "`DescriptorPoolSizes::inline_uniform_block` is `Some`, but the `vk_13::inline_uniform_block` feature is not enabled",
                ))?
            }
            if !total_bytes.get().is_multiple_of(4) {
                Err(err!(
                    "`DescriptorPoolSizes::inline_uniform_block` `total_bytes` `{total_bytes}` is not a multiple of `4`",
                ))?
            }
            inline_uniform_block_info = Some(vk::DescriptorPoolInlineUniformBlockCreateInfo::default()
                .max_inline_uniform_block_bindings(max_descriptors.get())
            );
            pool_sizes.push(vk::DescriptorPoolSize {
                ty: vk::DescriptorType::INLINE_UNIFORM_BLOCK,
                descriptor_count: total_bytes.get(),
            });
        }
        let create_info = vk::DescriptorPoolCreateInfo::default()
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
            .max_sets(attributes.max_sets.get())
            .pool_sizes(&pool_sizes)
            .with(|info| {
                if let Some(next) = &mut inline_uniform_block_info {
                    info.push_next(next)
                } else {
                    info
                }
            });
        let handle = device.use_allocation_callbacks(|allocator| unsafe {
            device.functions()
                .create_descriptor_pool(&create_info, allocator)
        }).describe_err("`vkCreateDescriptorPool` failed")?;
        let guard = DropGuard::new((device, handle), |(device, handle)| {
            device.use_allocation_callbacks(|allocator| unsafe {
                device.functions()
                    .destroy_descriptor_pool(handle, allocator);
            })
        });
        let mut inner = NonNull::dangling();
        let mut tag_slice = None;
        let pack_allocation = if let Some(tag) = attributes.tag {
            let mut tag_ptr = NonNull::dangling();
            let allocation = pack_alloc(
                &alloc,
                [
                    pack_block(&mut inner, 1).unwrap(),
                    pack_block(&mut tag_ptr, tag.len()).unwrap(),
                ]
            ).expect("allocation failed");
            unsafe {
                tag.as_ptr()
                    .copy_to_nonoverlapping(
                        tag_ptr.as_ptr(),
                        tag.len(),
                    );
            }
            tag_slice = Some(NonNull::slice_from_raw_parts(
                tag_ptr,
                tag.len()
            ));
            allocation
        } else {
            pack_alloc(
                &alloc,
                [
                    pack_block(&mut inner, 1).unwrap(),
                ]
            ).expect("allocation failed")
        };
        assert!(pack_allocation.0.addr() == inner.addr());
        let device = DropGuard::dismiss(guard).0;
        unsafe {
            inner.write(Inner {
                device,
                handle: Mutex::new(handle),
                ref_count: AtomicU64::new(1),
                attributes: attributes.map_tag(|_| tag_slice.unwrap()),
                pack_layout: pack_allocation.1,
            });
        }
        Ok(Self {
            inner,
            alloc
        })
    }

    #[inline]
    unsafe fn inner(&self) -> &Inner {
        unsafe {
            self.inner.as_ref()
        }
    }

    /// Returns the device used to create this pool.
    #[inline]
    pub fn device(&self) -> &Device {
        unsafe {
            &self.inner().device
        }
    }

    /// Returns the tag assigned to this pool.
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        Some(unsafe {
            let tag = self.inner().attributes.tag?;
            str::from_utf8_unchecked(
                tag.as_ref()
            )
        })
    }

    /// Returns the attributes used to create this pool.
    #[inline]
    pub fn attributes(&self) -> DescriptorPoolAttributes<'_> {
        unsafe {
            self.inner().attributes
                .map_tag(|t| {
                    str::from_utf8_unchecked(t.as_ref())
                })
        }
    }

    /// Allocates and initializes a [`DescriptorSet`] with this pool.
    ///
    /// # Parameters
    /// - `attributes`: a [`DescriptorSetAttributes`] value containing the resources used in
    ///   updating the descriptor set and which set in `pipeline_layout` is used to allocate this set.
    /// - `pipeline_layout`: the pipeline layout which is used to allocate this set.
    /// - `alloc`: this is **not** a GPU memory allocator, but a regular allocator implementing
    ///   [`Allocator`]. It is used for allocating needed data for the [`DescriptorSet`] structure.
    ///   If the allocator fails to allocate, this function will panic. No allocations are made
    ///   if the returned [`PoolAllocationResult`] is not `Ok`.
    ///
    /// # Valid usage
    /// - For each matched [`DescriptorType`] in the descriptor set layout, the associated
    ///   [pool size] **must** have been created with a value different from `None`.
    ///
    /// [pool size]: DescriptorPoolSizes
    pub fn create_descriptor_set<'a>(
        &self,
        attributes: DescriptorSetAttributes<'a>,
        pipeline_layout: &PipelineLayout,
        alloc: impl Into<Option<&'a AnyAllocator>>,
    ) -> Result<PoolAllocationResult, Error> {
        self.device().use_tmp_alloc(|tmp_alloc| {
            let pipeline_layout = pipeline_layout.clone();
            if let Some(tag) = self.tag() {
                log::trace!("validating `DescriptorSet` `{tag}`");
            }
            let &set_layout = pipeline_layout
                .set_layouts()
                .get(attributes.set as usize)
                .ok_or_else(|| err!(
                    "no set `{}` in `pipeline_layout",
                    attributes.set,
                ))?;
            let flags = pipeline_layout
                .set_flags()[attributes.set as usize];
            let last_binding = pipeline_layout
                .last_binding_per_set()
                [attributes.set as usize];
            if flags.contains(DescriptorSetLayoutFlags::PUSH_DESCRIPTOR)
            {
                Err(err!(
                    "`set` is a push descriptor set",
                ))?
            }
            let pool = self.handle();
            let mut buffer_count = 0;
            let mut sampler_count = 0;
            let mut image_count = 0;
            let mut unique_image_info_count = 0;
            let mut inline_uniform_count = 0;
            for b in attributes.bindings.iter() {
                match b.resources {
                    BindingResources::Buffer(x) => buffer_count += x.len() as u32,
                    BindingResources::Image(x) => {
                        let len = x.len() as u32;
                        image_count += len;
                        unique_image_info_count += len;
                    },
                    BindingResources::Sampler(x) => {
                        let len = x.len() as u32;
                        sampler_count += len;
                        unique_image_info_count += len;
                    },
                    BindingResources::ImageSampler(x) => {
                        let len = x.len() as u32;
                        image_count += len;
                        sampler_count += len;
                        unique_image_info_count += len;
                    },
                    BindingResources::InlineUniformBlock(_) => {
                        inline_uniform_count += 1;
                    },
                }
            }
            let mut handle = vk::DescriptorSet::null();
            if let Err(res) = unsafe { self.device()
                .functions()
                .allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default()
                        .descriptor_pool(*pool)
                        .set_layouts(&[set_layout]),
                    slice::from_mut(&mut handle),
                )
            } {
                if res == vk::Result::ERROR_FRAGMENTED_POOL {
                    return Ok(PoolAllocationResult::Fragmented)
                } else if res == vk::Result::ERROR_OUT_OF_POOL_MEMORY {
                    return Ok(PoolAllocationResult::OutOfPoolMemory)
                } else {
                    Err(Error::new(Some(res), "`vkAllocateDescriptorSets` failed"))?
                }
            }
            let alloc = alloc.into().cloned().unwrap_or_default();
            let mut buffers = FixedVec32::with_capacity_in(
                buffer_count,
                alloc.clone(),
            ).expect("allocation with `alloc` failed");
            let mut samplers = FixedVec32::with_capacity_in(
                sampler_count,
                alloc.clone(),
            ).expect("allocation with `alloc` failed");
            let mut images = FixedVec32::with_capacity_in(
                image_count,
                alloc.clone(),
            ).expect("allocation with `alloc` failed"); 
            let mut binding_numbers = FixedVec32::with_capacity_in(
                attributes.bindings.len() as u32,
                alloc.clone()
            ).expect("allocation with `alloc` failed");
            let mut image_infos = FixedVec32::with_capacity_in(
                unique_image_info_count,
                tmp_alloc,
            ).unwrap();
            let mut buffer_infos = FixedVec32::with_capacity_in(
                buffer_count,
                tmp_alloc,
            ).unwrap();
            let mut inline_uniform_writes = FixedVec32::with_capacity_in(
                inline_uniform_count,
                tmp_alloc
            ).unwrap();
            let mut writes = FixedVec32::with_capacity_in(
                attributes.bindings.len() as u32,
                tmp_alloc,
            ).unwrap();
            for resource in pipeline_layout.resources()
                .iter()
                .filter(|r| r.set == attributes.set)
            {
                let binding = attributes.bindings
                    .iter()
                    .find(|b| b.binding == resource.binding)
                    .ok_or_else(|| err!(
                        "`bindings` is missing binding with binding number `{}`",
                        resource.binding,
                    ))?;
                binding_numbers.push(binding.binding);
                let max_count = __variant_some!(
                    ShaderResourceCount::Static = resource.count
                ).unwrap() as usize;
                let allow_variable = flags
                    .contains(DescriptorSetLayoutFlags::VARIABLE_DESCRIPTOR_COUNT)
                    && resource.binding == last_binding;
                macro_rules! check_count {
                    ($b:ident) => {
                        if allow_variable {
                            if $b.len() > max_count {
                                Err(err!(
                                    "the number of resources provided for binding `{}` is greater than the upper bound `{max_count}`",
                                    resource.binding,
                                ))?
                            }
                        } else if $b.len() != max_count {
                            Err(err!(
                                "the number of resource provided for binding `{}` is not equal to the descriptor count `{max_count}`",
                                resource.binding,
                            ))?
                        }
                    };
                }
                match resource.ty {
                    DescriptorType::Sampler => {
                        let BindingResources::Sampler(s) = binding.resources else {
                            Err(err!(
                                "mismatched descriptor types: expected `Sampler` for binding `{}`",
                                resource.binding,
                            ))?
                        };
                        check_count!(s);
                        let current_len = image_infos.len();
                        for &sampler in s.iter() {
                            samplers.push(sampler.clone());
                            image_infos.push(vk::DescriptorImageInfo {
                                sampler: sampler.handle(),
                                image_view: vk::ImageView::null(),
                                image_layout: vk::ImageLayout::UNDEFINED,
                            });
                        }
                        let slice_ptr = NonNull::from_ref(&image_infos[current_len as usize..]);
                        writes.push(
                            vk::WriteDescriptorSet {
                                descriptor_count: slice_ptr.len() as u32,
                                p_image_info: slice_ptr.as_ptr().cast(),
                                ..Default::default()
                            }.dst_binding(binding.binding)
                            .dst_array_element(0)
                            .descriptor_type(vk::DescriptorType::SAMPLER)
                        );
                    },
                    DescriptorType::CombinedImageSampler => {
                        unsafe {
                            if self.inner().attributes
                                .pool_sizes.combined_image_sampler.is_none()
                            {
                                Err(err!(
                                    "descriptor type is `CombinedImageSampler`, but the descriptor was created with {}",
                                    "`DescriptorPoolSizes::combined_image_sampler` set to `None`",
                                ))?
                            }
                        }
                        let BindingResources::ImageSampler(s) = binding.resources else {
                            Err(err!(
                                "mismatched descriptor types: expected `ImageSampler` for binding `{}`",
                                resource.binding,
                            ))?
                        };
                        check_count!(s);
                        let current_len = image_infos.len();
                        for (i, image_sampler) in s.iter().copied().enumerate() {
                            samplers.push(image_sampler.sampler.clone());
                            images.push(ImageResource {
                                view: image_sampler.image_view.clone(),
                                layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                                access: vk::AccessFlags2::SHADER_SAMPLED_READ,
                                stage: resource.execution_model.into(),
                            });
                            if !image_sampler.image_view
                                .image()
                                .usage()
                                .contains(ImageUsages::SAMPLED)
                            {
                                Err(err!(
                                    "the image of the image view at binding `{}` and index `{i}` wasn't created with the `SAMPLED` usage",
                                    binding.binding,
                                ))?
                            }
                            image_infos.push(vk::DescriptorImageInfo {
                                sampler: image_sampler.sampler.handle(),
                                image_view: image_sampler.image_view.handle(),
                                image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                            });
                        }
                        let slice_ptr = NonNull::from_ref(&image_infos[current_len as usize..]);
                        writes.push(
                            vk::WriteDescriptorSet {
                                descriptor_count: slice_ptr.len() as u32,
                                p_image_info: slice_ptr.as_ptr().cast(),
                                ..Default::default()
                            }.dst_binding(binding.binding)
                            .dst_array_element(0)
                            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                        );
                    },
                    DescriptorType::SampledImage => {
                        unsafe {
                            if self.inner().attributes
                                .pool_sizes.sampled_image.is_none()
                            {
                                Err(err!(
                                    "descriptor type is `SampledImage`, but the descriptor was created with {}",
                                    "`DescriptorPoolSizes::sampled_image` set to `None`",
                                ))?
                            }
                        }
                        let BindingResources::Image(s) = binding.resources else {
                            Err(err!(
                                "mismatched descriptor types: expected `Image` for binding `{}`",
                                resource.binding,
                            ))?
                        };
                        check_count!(s);
                        let current_len = image_infos.len();
                        for (i, view) in s.iter().copied().enumerate() {
                            images.push(ImageResource {
                                view: view.clone(),
                                layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                                access: vk::AccessFlags2::SHADER_SAMPLED_READ,
                                stage: resource.execution_model.into(),
                            });
                            if !view
                                .image()
                                .usage()
                                .contains(ImageUsages::SAMPLED)
                            {
                                Err(err!(
                                    "the image of the image view at binding `{}` and index `{i}` wasn't created with the `SAMPLED` usage",
                                    binding.binding,
                                ))?
                            }
                            image_infos.push(vk::DescriptorImageInfo {
                                sampler: vk::Sampler::null(),
                                image_view: view.handle(),
                                image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                            });
                        }
                        let slice_ptr = NonNull::from_ref(&image_infos[current_len as usize..]);
                        writes.push(
                            vk::WriteDescriptorSet {
                                descriptor_count: slice_ptr.len() as u32,
                                p_image_info: slice_ptr.as_ptr().cast(),
                                ..Default::default()
                            }.dst_binding(binding.binding)
                            .dst_array_element(0)
                            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                        );
                    },
                    DescriptorType::StorageImage => {
                        unsafe {
                            if self.inner().attributes
                                .pool_sizes.storage_image.is_none()
                            {
                                Err(err!(
                                    "descriptor type is `StorageImage`, but the descriptor was created with {}",
                                    "`DescriptorPoolSizes::storage_image` set to `None`",
                                ))?
                            }
                        }
                        let BindingResources::Image(s) = binding.resources else {
                            Err(err!(
                                "mismatched descriptor types: expected `Image` for binding `{}`",
                                resource.binding,
                            ))?
                        };
                        check_count!(s);
                        let current_len = image_infos.len();
                        let format = resource.image_format;
                        let image_attributes = resource.image_attributes;
                        for (i, view) in s.iter().copied().enumerate() {
                            if format != Format::Undefined
                                && view.format() != format
                            {
                                Err(err!(
                                    "image format mismatch: the shader resource image format is `{format}`, but the view format is `{}`",
                                    view.format(),
                                ))?
                            }
                            let features = LazyCell::new(|| self
                                .device()
                                .query_format_features_image(view.format())
                            );
                            if image_attributes.contains(ShaderImageAttributes::WRITE_WITHOUT_FORMAT)
                                && !features.contains(FormatFeatures::STORAGE_WRITE_WITHOUT_FORMAT)
                            {
                                Err(err!(
                                    "shader image is written to without format, but image format `{}` does not support `{}`",
                                    view.format(),
                                    "STORAGE_WRITE_WITHOUT_FORMAT"
                                ))?
                            }
                            if image_attributes.contains(ShaderImageAttributes::READ_WITHOUT_FORMAT)
                                && !features.contains(FormatFeatures::STORAGE_READ_WITHOUT_FORMAT)
                            {
                                Err(err!(
                                    "shader image is written to without format, but image format `{}` does not support `{}`",
                                    view.format(),
                                    "STORAGE_READ_WITHOUT_FORMAT"
                                ))?
                            }
                            if resource.image_attributes.contains(ShaderImageAttributes::STORAGE_ATOMIC)
                                && !features.contains(FormatFeatures::STORAGE_IMAGE_ATOMIC)
                            {
                                Err(err!(
                                    "shader image is used in atomic operations, but image format `{}` does not support `{}`",
                                    view.format(),
                                    "STORAGE_IMAGE_ATOMIC"
                                ))?
                            }
                            images.push(ImageResource {
                                view: view.clone(),
                                layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                                access:
                                    vk::AccessFlags2::SHADER_STORAGE_READ
                                    | vk::AccessFlags2::SHADER_STORAGE_WRITE,
                                stage: resource.execution_model.into(),
                            });
                            if !view
                                .image()
                                .usage()
                                .contains(ImageUsages::STORAGE)
                            {
                                Err(err!(
                                    "the image of the image view at binding `{}` and index `{i}` wasn't created with the `STORAGE` usage",
                                    binding.binding,
                                ))?
                            }
                            image_infos.push(vk::DescriptorImageInfo {
                                sampler: vk::Sampler::null(),
                                image_view: view.handle(),
                                image_layout: vk::ImageLayout::GENERAL,
                            });
                        }
                        let slice_ptr = NonNull::from_ref(&image_infos[current_len as usize..]);
                        writes.push(
                            vk::WriteDescriptorSet {
                                descriptor_count: slice_ptr.len() as u32,
                                p_image_info: slice_ptr.as_ptr().cast(),
                                ..Default::default()
                            }.dst_binding(binding.binding)
                            .dst_array_element(0)
                            .descriptor_type(vk::DescriptorType::STORAGE_IMAGE)
                        );
                    },
                    DescriptorType::UniformTexelBuffer | DescriptorType::StorageTexelBuffer => { todo!() },
                    DescriptorType::UniformBuffer => {
                        unsafe {
                            if self.inner().attributes
                                .pool_sizes.uniform_buffer.is_none()
                            {
                                Err(err!(
                                    "descriptor type is `UniformBuffer`, but the descriptor was created with {}",
                                    "`DescriptorPoolSizes::uniform_buffer` set to `None`",
                                ))?
                            }
                        }
                        let BindingResources::Buffer(buf) = binding.resources else {
                            Err(err!(
                                "mismatched descriptor types: expected `Buffer` for binding `{}`",
                                resource.binding,
                            ))?
                        };
                        check_count!(buf);
                        let current_len = buffer_infos.len();
                        for (i, buf) in buf.iter().copied().enumerate() {
                            buffers.push(BufferResource {
                                buffer: buf.buffer.clone(),
                                access: vk::AccessFlags2::UNIFORM_READ,
                                stage: resource.execution_model.into(),
                            });
                            if !buf.buffer
                                .usage()
                                .contains(BufferUsages::UNIFORM_BUFFER)
                            {
                                Err(err!(
                                    "the buffer at binding `{}` and index `{i}` wasn't created with the `UNIFORM_BUFFER` usage",
                                    binding.binding,
                                ))?
                            }
                            if buf.offset >= buf.buffer.size() {
                                Err(err!(
                                    "the `BufferBinding::offset` at binding `{}` and index `{i}` is out of bounds of the buffer's size `{}`",
                                    binding.binding,
                                    buf.buffer.size(),
                                ))?
                            }
                            let mut range = vk::WHOLE_SIZE;
                            if let Some(r) = buf.range {
                                range = r.get();
                                if buf.offset + r.get() > buf.buffer.size() {
                                    Err(err!(
                                        "the `BufferBinding::offset` + `range` at binding `{}` and index `{i}` is out of bounds of the buffer's size `{}`",
                                        binding.binding,
                                        buf.buffer.size(),
                                    ))?
                                }
                            }
                            buffer_infos.push(vk::DescriptorBufferInfo {
                                buffer: buf.buffer.handle(),
                                offset: buf.offset,
                                range,
                            });
                        }
                        let slice_ptr = NonNull::from_ref(&buffer_infos[current_len as usize..]);
                        writes.push(
                            vk::WriteDescriptorSet {
                                descriptor_count: slice_ptr.len() as u32,
                                p_buffer_info: slice_ptr.as_ptr().cast(),
                                ..Default::default()
                            }.dst_binding(binding.binding)
                            .dst_array_element(0)
                            .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                        );
                    },
                    DescriptorType::StorageBuffer => {
                        unsafe {
                            if self.inner().attributes
                                .pool_sizes.storage_buffer.is_none()
                            {
                                Err(err!(
                                    "descriptor type is `StorageBuffer`, but the descriptor was created with {}",
                                    "`DescriptorPoolSizes::storage_buffer` set to `None`",
                                ))?
                            }
                        }
                        let BindingResources::Buffer(buf) = binding.resources else {
                            Err(err!(
                                "mismatched descriptor types: expected `Buffer` for binding `{}`",
                                resource.binding,
                            ))?
                        };
                        check_count!(buf);
                        let current_len = buffer_infos.len();
                        for (i, buf) in buf.iter().copied().enumerate() {
                            buffers.push(BufferResource {
                                buffer: buf.buffer.clone(),
                                access:
                                    vk::AccessFlags2::SHADER_STORAGE_READ
                                    | vk::AccessFlags2::SHADER_STORAGE_WRITE,
                                stage: resource.execution_model.into(),
                            });
                            if !buf.buffer
                                .usage()
                                .contains(BufferUsages::STORAGE_BUFFER)
                            {
                                Err(err!(
                                    "the buffer at binding `{}` and index `{i}` wasn't created with the `STORAGE_BUFFER` usage",
                                    binding.binding,
                                ))?
                            }
                            if buf.offset >= buf.buffer.size() {
                                Err(err!(
                                    "the `BufferBinding::offset` at binding `{}` and index `{i}` is out of bounds of the buffer's size `{}`",
                                    binding.binding,
                                    buf.buffer.size(),
                                ))?
                            }
                            let mut range = vk::WHOLE_SIZE;
                            if let Some(r) = buf.range {
                                range = r.get();
                                if buf.offset + r.get() > buf.buffer.size() {
                                    Err(err!(
                                        "the `BufferBinding::offset` + `range` at binding `{}` and index `{i}` is out of bounds of the buffer's size `{}`",
                                        binding.binding,
                                        buf.buffer.size(),
                                    ))?
                                }
                            }
                            buffer_infos.push(vk::DescriptorBufferInfo {
                                buffer: buf.buffer.handle(),
                                offset: buf.offset,
                                range,
                            });
                        }
                        let slice_ptr = NonNull::from_ref(&buffer_infos[current_len as usize..]);
                        writes.push(
                            vk::WriteDescriptorSet {
                                descriptor_count: slice_ptr.len() as u32,
                                p_buffer_info: slice_ptr.as_ptr().cast(),
                                ..Default::default()
                            }.dst_binding(binding.binding)
                            .dst_array_element(0)
                            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                        );
                    },
                    DescriptorType::InlineUniformBlock => {
                        unsafe {
                            if self.inner().attributes
                                .pool_sizes.inline_uniform_block.is_none()
                            {
                                Err(err!(
                                    "descriptor type is `InlineUniformBlock`, but the descriptor was created with {}",
                                    "`DescriptorPoolSizes::inline_uniform_block` set to `None`",
                                ))?
                            }
                        }
                        let BindingResources::InlineUniformBlock(inline) = binding.resources else {
                            Err(err!(
                                "mismatched descriptor types: expected `InlineUniformBlock` for binding `{}`",
                                resource.binding,
                            ))?
                        };
                        if allow_variable {
                            if inline.data.len() > max_count {
                                Err(err!(
                                    "the number of resources provided for binding `{}` is greater than the upper bound `{max_count}`",
                                    resource.binding,
                                ))?
                            }
                        } else if inline.data.len() != max_count {
                            Err(err!(
                                "the number of resource provided for binding `{}` is not equal to the descriptor count `{max_count}`",
                                resource.binding,
                            ))?
                        }
                        if !inline.data.len().is_multiple_of(4) {
                            Err(err!(
                                "the length of the `data` `{}` of a `InlineUniformBlock` binding at binding number `{}` is not a multiple of `4`",
                                inline.data.len(),
                                binding.binding,
                            ))?
                        }
                        let write: *mut vk::WriteDescriptorSetInlineUniformBlock = inline_uniform_writes
                            .push_mut(vk::WriteDescriptorSetInlineUniformBlock::default()
                                .data(inline.data)
                            );
                        writes.push(
                            vk::WriteDescriptorSet {
                                descriptor_count: inline.data.len() as u32,
                                ..Default::default()
                            }.dst_binding(binding.binding)
                            .dst_array_element(0)
                            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                            // SAFETY: `FixedVec` doesn't reallocate.
                            .push_next(unsafe { &mut *write })
                        );
                    },
                }
            }
            for write in &mut writes {
                write.dst_set = handle;
            }
            unsafe {
                self.device()
                    .functions()
                    .update_descriptor_sets(
                        &writes, &[],
                    );
            }
            Ok(PoolAllocationResult::Ok(unsafe {
                DescriptorSet::new(
                    self.clone(),
                    handle,
                    pipeline_layout,
                    attributes,
                    binding_numbers,
                    DescriptorSetResources {
                        buffers,
                        images,
                        _samplers: samplers,
                    })
            }))
        }) 
    }

    pub(super) unsafe fn free_descriptor_set(&self, set: vk::DescriptorSet) {
        unsafe {
            let handle = self.handle();
            if let Err(err) = self.device()
                .functions()
                .free_descriptor_sets(
                    *handle,
                    &[set]
                )
            {
                log::error!("`vkFreeDescriptorSets` failed: Vulkan error `{err}` for set `{set:?}`")
            }
        }
    }

    #[inline]
    pub(crate) fn handle(&self) -> MutexGuard<'_, vk::DescriptorPool> {
        unsafe {
            self.inner().handle.lock()
        }
    }
}

impl Clone for DescriptorPool
{

    #[inline]
    fn clone(&self) -> Self {
        unsafe {
            self.inner.as_ref().ref_count
                .add(1, atomic::Ordering::AcqRel);
        }
        Self {
            inner: self.inner,
            alloc: self.alloc.clone(),
        }
    }
}

impl Drop for DescriptorPool
{

    #[inline]
    fn drop(&mut self) {
        unsafe {
            let ref_count = self.inner.as_ref()
                .ref_count
                .fetch_sub(1, atomic::Ordering::AcqRel);
            if ref_count == 1 {
                let device = &self.inner.as_ref().device;
                device.use_allocation_callbacks(|cb| {
                    device
                        .functions()
                        .destroy_descriptor_pool(
                            *self.inner.as_mut().handle.get_mut(),
                            cb,
                        );
                });
                let pack_layout = self.inner().pack_layout;
                let tag = self.inner().attributes.tag;
                self.inner.drop_in_place();
                if let Some(tag) = tag {
                    log::trace!("destroyed `DescriptorPool` `{}`", str::from_utf8_unchecked(
                        tag.as_ref()
                    ))
                }
                self.alloc
                    .deallocate(self.inner.cast(), pack_layout);
            }
        }
    }
}
