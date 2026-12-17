use tuhka::vk;

use crate::*;

use mem::alloc_vec::FixedVec32;

/// Parameters of a [compute pass].
///
/// [compute pass]: CommandBufferRecorder::compute_pass
#[derive(Clone, Copy)]
pub struct ComputePassAttributes<'a> {
    /// An optional debug tag of this compute pass.
    pub tag: Option<&'a str>,
    #[doc(hidden)]
    pub _non_exhaustive: (),
}

/// An actively recording compute pass.
///
/// To record a compute pass use the [`CommandBufferRecorder::compute_pass`] method.
pub struct ActiveComputePass<'a, 'buffer> {
    tag: Option<&'a str>,
    pipeline: &'a ComputePipeline,
    recorder: &'a mut CommandBufferRecorder<'buffer>,
    descriptor_status: FixedVec32<DescriptorSetStatus<'a>, &'a dyn Allocator>,
}

impl<'buffer> CommandBufferRecorder<'buffer> {

    /// Starts recording a render pass.
    ///
    /// # Panics
    /// Panics if an allocation with `alloc` fails.
    ///
    /// # Valid usage
    /// In addition to the valid usages of [`ComputePipelineAttributes`]:
    /// - The queue of the command buffer **must** support graphics operations (its [queue flags]
    ///   **must** contain the [`COMPUTE`] bit).
    ///
    /// [queue flags]: DeviceQueue::flags
    /// [`COMPUTE`]: QueueFlags::COMPUTE
    pub fn compute_pass<'a>(
        &'a mut self,
        attributes: ComputePipelineAttributes<'a>,
        pipeline: &'a ComputePipeline,
        alloc: &'a dyn Allocator,
    ) -> Result<ActiveComputePass<'a, 'buffer>, Error> {
        if let Some(tag) = &attributes.tag {
            log::trace!("validating `compute_pass` `{tag}`");
        }
        if !self.command_buffer
            .pool()
            .queue()
            .flags().contains(QueueFlags::COMPUTE)
        {
            Err(err!(
                "the queue of this command buffer doesn't support compute operations",
            ))?
        }
        unsafe {
            self.command_buffer
                .device()
                .functions()
                .cmd_bind_pipeline(
                    self.command_buffer.handle(),
                    vk::PipelineBindPoint::COMPUTE,
                    pipeline.handle()
                );
        }
        let mut descriptor_status = FixedVec32::with_capacity_in(
            pipeline.layout().set_layouts().len() as u32,
            alloc
        ).expect("allocation with `alloc` failed");
        for (set, count) in pipeline.layout()
            .bindings_per_set()
            .iter().copied().enumerate_u32()
        {
            let mut bindings = FixedVec32::with_capacity_in(
                count,
                alloc
            ).expect("allocation with `alloc` failed");
            bindings.extend(pipeline.layout().resources()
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
        if let Some(tag) = &attributes.tag {
            log::trace!("begun `compute_pass` `{tag}`");
        }
        self.command_buffer.bound_compute_pipelines.push(pipeline.clone());
        Ok(ActiveComputePass {
            tag: attributes.tag,
            pipeline,
            recorder: self,
            descriptor_status,
        })
    }
}

impl<'a, 'buffer> ActiveComputePass<'a, 'buffer> {

    /// Returns [`GeneralPipelineCommands`], which **can** be used to bind shader resources.
    #[inline]
    pub fn pipeline_commands(&mut self) -> GeneralPipelineCommands<'_, 'a> {
        GeneralPipelineCommands { commands: self }
    }

    /// Dipatches compute tasks.
    ///
    /// # Valid usage
    /// - `group_count_x` **must** be less than the first element of
    ///   [`GpuLimits::max_compute_work_group_count`].
    /// - `group_count_y` **must** be less than the second element of
    ///   [`GpuLimits::max_compute_work_group_count`].
    /// - `group_count_y` **must** be less than the third element of
    ///   [`GpuLimits::max_compute_work_group_count`].  
    pub fn dispatch(
        &self,
        group_count_x: u32,
        group_count_y: u32,
        group_count_z: u32,
    ) -> Result<(), Error> {
        if let Some((set_index, binding)) = self.descriptor_status.iter()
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
        let device = self.recorder
            .command_buffer
            .device();
        let [x, y, z] = device.gpu_info().limits.max_compute_work_group_count();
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
        unsafe {
            device.functions().cmd_dispatch(
                command_buffer,
                group_count_x,
                group_count_y,
                group_count_z
            );
        }
        Ok(())
    }

    /// Finishes recording the pass.
    #[inline]
    pub fn finish(self) {}
}

impl<'a, 'buffer> Drop for ActiveComputePass<'a, 'buffer> {

    fn drop(&mut self) {
        if let Some(tag) = self.tag {
            log::trace!("ending `compute_pass` `{tag}`");
        }
    }
}

impl<'a, 'buffer> PipelineCommands<'a> for ActiveComputePass<'a, 'buffer> {

    fn allocator(&self) -> &'a dyn Allocator {
        *self.descriptor_status.allocator()
    }

    fn pipeline_layout(&self) -> Option<&PipelineLayout> {
        Some(self.pipeline.layout())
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

    fn descriptor_status_mut(&mut self) -> &mut [DescriptorSetStatus<'a>] {
        &mut self.descriptor_status
    }
}
