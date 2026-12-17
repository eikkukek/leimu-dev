use core::{
    ptr::NonNull,
    str,
    slice,
    alloc,
};

use tuhka::vk;

use crate::*;
use mem::pack::pack_block;
use sync::atomic::AtomicU64;

/// Specifies parameters for [`ComputePipeline`] creation.
///
/// This **can** be used to create a [`ComputePipeline`] with [`Device::create_compute_pipeline`].
#[derive(Default, Clone)]
pub struct ComputePipelineAttributes<'a> {
    /// An optional debug of the pipeline.
    pub tag: Option<&'a str>, 
    /// Specifies additional attributes for the compute stage of the pipeline.
    pub stage_attributes: Option<ShaderStagePipelineAttributes>,
}

impl ComputePipelineAttributes<'_> {

    /// Calculates how much extra (CPU) memory the created [`MeshPipeline`] will allocate.
    #[inline]
    pub fn calculate_allocation_size(&self) -> usize {
        size_of::<Inner>()
        + self.tag.map(|t| t.len()).unwrap_or(0)
    }
}

struct Inner {
    device: Device,
    tag: Option<NonNull<[u8]>>,
    ref_count: AtomicU64,
    handle: vk::Pipeline,
    layout: PipelineLayout,
    pack_layout: alloc::Layout,
}

impl Inner {

    #[inline]
    fn tag(&self) -> Option<&str> {
        let tag = self.tag?;
        unsafe {
            Some(str::from_utf8_unchecked(tag.as_ref()))
        }
    }
}

impl Drop for Inner {

    fn drop(&mut self) {
        unsafe {
            self.device.use_allocation_callbacks(|allocator| {
                self.device
                    .functions()
                    .destroy_pipeline(self.handle, allocator);
            });
            if let Some(tag) = self.tag() {
                log::trace!("destroyed `ComputePipeline` `{tag}`");
            }
        }
    }
}

/// A compute pipeline.
///
/// To create this pipeline, use [`Device::create_compute_pipeline`].
pub struct ComputePipeline {
    inner: NonNull<Inner>,
    alloc: AnyAllocator,
}

__ref_counted!(ComputePipeline);

unsafe impl Send for ComputePipeline {}
unsafe impl Sync for ComputePipeline {}

impl ComputePipeline {

    pub(crate) fn new(
        device: Device,
        attributes: ComputePipelineAttributes<'_>,
        layout: PipelineLayout,
        cache: Option<PipelineCache>,
        alloc: AnyAllocator,
        tmp_alloc: &dyn Allocator,
    ) -> Result<Self, ComputePipelineError> {
        if let Some(tag) = attributes.tag {
            log::trace!("validating `ComputePipeline` `{tag}`");
        }
        let PipelineLayoutTypeInner::Compute { compute } = layout
            .ty()
            .inner()
        else {
            return Err(ComputePipelineError::MismatchedPipelineLayoutType);
        };
        let mut specialization_map_entries = None;
        let mut specialization_data = None;
        let mut specialization_info = None;
        let mut required_subgroup_size = None;
        let mut shader_stage_info = Default::default();
        for (stage, attr) in [(compute, &attributes.stage_attributes)]
            .into_iter()
        {
            let mut spec_map_entries: Box<[_], _> = stage
                .specialization_entries()
                .iter()
                .map(|_| vk::SpecializationMapEntry::default())
                .collect_in(tmp_alloc).unwrap();
            let mut spec_data: Box<[_], _> = stage
                .specialization_entries()
                .iter()
                .map(|_| [0; 8])
                .collect_in(tmp_alloc).unwrap();
            for (i, spec_entry) in stage.specialization_entries().iter().enumerate_u32() {
                let (bytes, size) = spec_entry.value.as_bytes();
                spec_data[i as usize] = bytes;
                spec_map_entries[i as usize] = vk::SpecializationMapEntry::default()
                    .constant_id(spec_entry.spec_id)
                    .offset(i * 8)
                    .size(size);
            }
            let spec_map_entries: *const _ = specialization_map_entries.insert(spec_map_entries);
            let spec_data: *const _ = specialization_data.insert(spec_data);
            let specialization_info: *const _ = specialization_info.insert(vk::SpecializationInfo::default()
                // SAFETY: the value does not move
                .map_entries(unsafe { &*spec_map_entries })
                // SAFETY: the value does not move
                .data(bytemuck::cast_slice(unsafe { &*spec_data }))
            );
            let mut flags = vk::PipelineShaderStageCreateFlags::empty();
            let mut info = vk::PipelineShaderStageCreateInfo::default()
                .flags(flags)
                .stage(stage.entry_point().execution_model.into())
                .module(stage.module().handle())
                .name(stage.entry_point().name)
                // SAFETY: `FixedVec` doesn't reallocate
                .specialization_info(Some(unsafe { &*specialization_info }));
            if let Some(attr) = attr {
                match attr.subgroup_size_control {
                    None => {},
                    Some(ShaderSubgroupSizeControl::Varying) => {
                        if !device.is_feature_enabled(vk_13::subgroup_size_control::NAME) {
                            Err(ComputePipelineError::ShaderSubgroupSizeControlWithoutFeature)?
                        }
                        flags |= vk::PipelineShaderStageCreateFlags::ALLOW_VARYING_SUBGROUP_SIZE;
                    },
                    Some(ShaderSubgroupSizeControl::Required { subgroup_size }) => {
                        let props = device
                            .get_feature(vk_13::subgroup_size_control::NAME)
                            .ok_or(ComputePipelineError::ShaderSubgroupSizeControlWithoutFeature)?;
                        if !props.required_subgroup_size_stages
                            .contains(stage.entry_point().execution_model.into())
                        {
                            Err(ComputePipelineError::UnsupportedRequiredSubgroupSize)?
                        }
                        if !(props.min_subgroup_size..=props.max_subgroup_size)
                            .contains(&subgroup_size)
                        {
                            Err(ComputePipelineError::InvalidRequiredRequiredSubgroupSize {
                                required_size: subgroup_size,
                                min_size: props.min_subgroup_size,
                                max_size: props.max_subgroup_size
                            })?
                        }
                        let required: *mut _ = required_subgroup_size.insert(
                            vk::PipelineShaderStageRequiredSubgroupSizeCreateInfo::default()
                                .required_subgroup_size(subgroup_size)
                        );
                        // SAFETY: the value does not move
                        info = info.push_next(unsafe { &mut *required });
                    },
                }
            }
            shader_stage_info = info;
        }
        let create_info = vk::ComputePipelineCreateInfo::default()
            .stage(shader_stage_info)
            .layout(layout.handle());
        let cache = cache
            .as_ref()
            .map(|cache| cache.handle());
        let mut handle = vk::Pipeline::null();
        unsafe {
            device.use_allocation_callbacks(|cb| {
                device.functions()
                    .create_compute_pipelines(
                        cache.as_ref()
                            .map(|cache| **cache)
                            .unwrap_or(vk::PipelineCache::null()),
                        &[create_info],
                        cb,
                        slice::from_mut(&mut handle),
                    )
            }).map_err(|err| VulkanError {
                function: "vkCreateGraphicsPipelines",
                err,
            })?
        };
        let mut inner_ptr = NonNull::dangling();
        let pack_allocation = util::pack_alloc_maybe_tag::<1, 2>(
            [
                pack_block(&mut inner_ptr, 1).unwrap(),
            ],
            attributes.tag,
            &alloc,
        ).expect("allocation with `alloc` failed");
        assert_eq!(pack_allocation.allocation.0.addr(), inner_ptr.addr());
        if let Some(tag) = attributes.tag {
            log::trace!("created `ComputePipeline` `{tag}`");
        }
        unsafe {
            inner_ptr.write(Inner {
                device,
                tag: pack_allocation.tag,
                ref_count: AtomicU64::new(1),
                handle,
                layout,
                pack_layout: pack_allocation.allocation.1,
            });
        }
        Ok(Self {
            inner: inner_ptr,
            alloc,
        })
    }

    unsafe fn inner(&self) -> &Inner {
        unsafe {
            self.inner.as_ref()
        }
    }

    /// Returns the tag assigned to this pipeline.
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        unsafe {
            self.inner().tag()
        }
    }
    
    /// Returns the [`PipelineLayout`] used to create this pipeline.
    #[inline]
    pub fn layout(&self) -> &PipelineLayout {
        unsafe {
            &self.inner().layout
        }
    }

    #[inline]
    pub(crate) fn handle(&self) -> vk::Pipeline {
        unsafe {
            self.inner().handle
        }
    }
}
