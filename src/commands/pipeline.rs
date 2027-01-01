use core::slice;

use tuhka::vk;

use crate::*;
use mem::alloc_vec::FixedVec32;

pub(crate) struct DescriptorBindingStatus {
    pub binding: u32,
    pub is_bound: bool,
}

pub(crate) struct DescriptorSetStatus<'a> {
    pub bindings: FixedVec32<DescriptorBindingStatus, &'a dyn Allocator>,
}

impl<'a> DescriptorSetStatus<'a> {
    #[inline]
    pub fn iter(&self) -> slice::Iter<'_, DescriptorBindingStatus> {
        self.bindings.iter()
    }
    #[inline]
    pub fn iter_mut(&mut self) -> slice::IterMut<'_, DescriptorBindingStatus> {
        self.bindings.iter_mut()
    } 
}

impl<'a, 'b> IntoIterator for &'a DescriptorSetStatus<'b> {

    type Item = &'a DescriptorBindingStatus;
    type IntoIter = slice::Iter<'a, DescriptorBindingStatus>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.bindings.iter()
    }
}

impl<'a, 'b> IntoIterator for &'a mut DescriptorSetStatus<'b> {

    type Item = &'a mut DescriptorBindingStatus;
    type IntoIter = slice::IterMut<'a, DescriptorBindingStatus>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.bindings.iter_mut()
    }
}

pub(crate) trait PipelineCommands<'a> {

    fn allocator(&self) -> &'a dyn Allocator;
    fn pipeline_layout(&self) -> Option<&PipelineLayout>;
    fn bind_point(&self) -> vk::PipelineBindPoint;
    fn command_buffer(&self) -> &CommandBuffer;
    fn command_buffer_mut(&mut self) -> &mut CommandBuffer;
    fn descriptor_status_mut(&mut self) -> &mut [DescriptorSetStatus<'a>];
    #[inline]
    fn push_descriptor_set(&mut self, set: DescriptorSet) {
        self.command_buffer_mut().descriptor_sets.push(set);
    }
}

/// A generic structs, which holds
pub struct GeneralPipelineCommands<'a, 'b> {
    pub(super) commands: &'a mut dyn PipelineCommands<'b>,
}

impl<'a, 'b> GeneralPipelineCommands<'a, 'b>
{
   
    /// Pushes a resource binding directly to the command buffer.
    ///
    /// # Valid usage
    /// - A pipeline **must** be currently bound.
    /// - There **must** exist a resource with the `set` and `binding` in the currently bound
    ///   pipeline's [`PipelineLayout`], and:
    ///     - the set **must** have been created with the
    ///       [`DescriptorSetLayoutAttributes::push_descriptor`] set to `true`, and
    ///     - the binding **must** be compatible with `resources` as described in the
    ///       `Applicable descriptor types` section of the variant, and
    ///     - the number of resources in `resources` **must** be equal to the number of resources in
    ///       the binding.
    #[inline]
    pub fn push_descriptor_binding(
        &mut self,
        set: u32,
        binding: u32,
        resources: BindingResources,
    ) -> Result<(), Error> {
        let layout = self.commands
            .pipeline_layout()
            .ok_or_else(|| err!("no pipeline bound"))?
            .clone();
        let Some(binding) = layout
            .resources()
            .iter()
            .find(|r| r.set == set && r.binding == binding)
        else {
            Err(err!(
                "no resource with set `{set}' and binding `{binding}` found in the pipeline layout"
            ))?
        };
        if !layout.set_flags()[set as usize].contains(DescriptorSetLayoutFlags::PUSH_DESCRIPTOR) {
            Err(err!(
                "set `{set}` is not a push descriptor set",
            ))?
        }
        let alloc = self.commands.allocator();
        match resources {
            BindingResources::Buffer(bufs) => {
                if !matches!(
                    binding.ty,
                    DescriptorType::UniformBuffer |
                    DescriptorType::StorageBuffer
                ) {
                    Err(err!(
                        "`BindingResources::Buffer` provided, but descriptor type is not {}",
                        "`UniformBuffer` or `StorageBuffer`",
                    ))?
                }
                let count = __variant_some!(ShaderResourceCount::Static = binding.count)
                    .unwrap();
                if bufs.len() != count as usize
                {
                    Err(err!(
                        "pipeline binding count `{count}` is not the same as `BindingResource::Buffer` count",
                    ))?
                }
                let mut err = None;
                let mut buffer_infos = FixedVec32::with_capacity_in(
                    bufs.len() as u32,
                    alloc,
                ).unwrap();
                let queue_family_index = self.commands
                    .command_buffer().pool()
                    .queue().family_index();
                let cache = self.commands.command_buffer_mut()
                    .state_cache.as_mut().unwrap();
                let stage = binding.execution_model.into();
                let access = if binding.ty == DescriptorType::UniformBuffer {
                    vk::AccessFlags2::SHADER_READ
                } else {
                    vk::AccessFlags2::SHADER_READ
                    | vk::AccessFlags2::SHADER_WRITE
                };
                buffer_infos.extend(bufs
                    .iter()
                    .enumerate()
                    .map_while(|(i, b)| {
                        let size = b.buffer.size();
                        if size <= b.offset {
                            err = Some(err!(
                                "buffer size `{size}` at index `{i}` is less than or equal to `offset` `{}`",
                                b.offset,
                            ));
                            None?
                        }
                        let mut range = vk::WHOLE_SIZE;
                        if let Some(r) = b.range {
                            range = r.get();
                            if b.offset + r.get() > size {
                                err = Some(err!(
                                    "buffer size `{size}` at index `{i}` is less than `offset + range` (`{} + {}`)",
                                    b.offset, r,
                                ));
                                None?
                            }
                        }
                        if binding.ty == DescriptorType::UniformBuffer {
                            if !b.buffer
                                .usage()
                                .contains(BufferUsages::UNIFORM_BUFFER)
                            {
                                err = Some(err!(
                                    "buffer at index `{i}` cannot be used as a uniform buffer",
                                ));
                            }
                        } else if !b.buffer
                            .usage()
                            .contains(BufferUsages::STORAGE_BUFFER)
                        {
                            err = Some(err!(
                                "buffer at index `{i}` cannot be used as a storage buffer",
                            ));
                        }
                        cache.insert_buffer(b.buffer.clone(), BufferState {
                            queue_family_index,
                            stage,
                            access,
                        });
                        Some(vk::DescriptorBufferInfo {
                            buffer: b.buffer.handle(),
                            offset: b.offset,
                            range,
                        })
                    }));
                if let Some(err) = err {
                    Err(err)?
                }
                let write = vk::WriteDescriptorSet::default()
                    .dst_binding(binding.binding)
                    .dst_array_element(0)
                    .descriptor_type(binding.ty.into())
                    .buffer_info(&buffer_infos);
                let device = self.commands.command_buffer().device();
                unsafe {
                    device.functions()
                        .cmd_push_descriptor_set(
                            self.commands.command_buffer().handle(),
                            self.commands.bind_point(),
                            layout.handle(),
                            binding.set,
                            &[write],
                        );
                }
            },
            BindingResources::Image(imgs) => {
                if !matches!(
                    binding.ty,
                    DescriptorType::StorageImage
                    | DescriptorType::SampledImage
                ) {
                    Err(err!(
                        "`BindingResources::Image` provided, but descriptor type is not {}",
                        "`StorageImage` or `SampledImage`",
                    ))?
                }
                let count = __variant_some!(ShaderResourceCount::Static = binding.count)
                    .unwrap();
                if imgs.len() != count as usize
                {
                    Err(err!(
                        "pipeline binding count `{count}` is not the same as `BindingResource::Image` count",
                    ))?
                }
                let mut err = None;
                let mut image_infos = FixedVec32::with_capacity_in(
                    imgs.len() as u32,
                    alloc,
                ).unwrap();
                let queue_family_index = self.commands
                    .command_buffer().pool()
                    .queue().family_index();
                let mut cache = self.commands.command_buffer_mut()
                    .state_cache.take().unwrap();
                let stage = binding.execution_model.into();
                let access = vk::AccessFlags2::SHADER_READ
                    | vk::AccessFlags2::SHADER_WRITE;
                image_infos.extend(imgs
                    .iter()
                    .enumerate()
                    .map_while(|(i, img)| {
                        let layout =
                        if binding.ty == DescriptorType::StorageImage {
                            if !img
                                .image()
                                .usage()
                                .contains(ImageUsages::STORAGE)
                            {
                                err = Some(err!(
                                    "image at index `{i}` cannot be used as a storage image",
                                ));
                                None?
                            }
                            vk::ImageLayout::GENERAL
                        } else {
                            if !img
                                .image()
                                .usage()
                                .contains(ImageUsages::SAMPLED)
                            {
                                err = Some(err!(
                                    "image at index `{i}` cannot be used as a sampled image",
                                ));
                                None?
                            }
                            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
                        };
                        unsafe {
                            cache.insert_image(
                                img.image().clone(),
                                ImageState {
                                    stage,
                                    access,
                                    queue_family_index,
                                    layout,
                                },
                                img.subresource_range(),
                                &self.commands.command_buffer().tmp_alloc,
                            );
                        }
                        cache.image_views
                            .insert((*img).clone());
                        Some(vk::DescriptorImageInfo {
                            sampler: vk::Sampler::null(),
                            image_view: img.handle(),
                            image_layout: layout,
                        })
                    }));
                self.commands.command_buffer_mut()
                    .state_cache = Some(cache);
                if let Some(err) = err {
                    Err(err)?
                }
                let write = vk::WriteDescriptorSet::default()
                    .dst_binding(binding.binding)
                    .dst_array_element(0)
                    .descriptor_type(binding.ty.into())
                    .image_info(&image_infos);
                let device = self.commands.command_buffer().device();
                unsafe {
                    device.functions()
                        .cmd_push_descriptor_set(
                            self.commands.command_buffer().handle(),
                            self.commands.bind_point(),
                            layout.handle(),
                            binding.set,
                            &[write],
                        );
                }
            },
            BindingResources::Sampler(samplers) => {
                if !matches!(
                    binding.ty,
                    DescriptorType::Sampler
                ) {
                    Err(err!(
                        "`BindingResources::Sampler` provided, but descriptor type is not {}",
                        "`Sampler`",
                    ))?
                }
                let count = __variant_some!(ShaderResourceCount::Static = binding.count)
                    .unwrap();
                if samplers.len() != count as usize
                {
                    Err(err!(
                        "pipeline binding count `{count}` is not the same as `BindingResource::Sampler` count",
                    ))?
                }
                let mut image_infos = FixedVec32::with_capacity_in(
                    samplers.len() as u32,
                    alloc,
                ).unwrap();
                let cache = self.commands.command_buffer_mut()
                    .state_cache.as_mut().unwrap();
                image_infos.extend(samplers
                    .iter()
                    .map(|sampler| {
                        cache.samplers.insert((*sampler).clone());
                        vk::DescriptorImageInfo {
                            sampler: sampler.handle(),
                            image_view: vk::ImageView::null(),
                            image_layout: vk::ImageLayout::from_raw(0),
                        }
                    }));
                let write = vk::WriteDescriptorSet::default()
                    .dst_binding(binding.binding)
                    .dst_array_element(0)
                    .descriptor_type(binding.ty.into())
                    .image_info(&image_infos);
                let device = self.commands.command_buffer().device();
                unsafe {
                    device.functions()
                        .cmd_push_descriptor_set(
                            self.commands.command_buffer().handle(),
                            self.commands.bind_point(),
                            layout.handle(),
                            binding.set,
                            &[write],
                        );
                }
            },
            BindingResources::ImageSampler(img_samplers) => {
                if !matches!(
                    binding.ty,
                    DescriptorType::CombinedImageSampler
                ) {
                    Err(err!(
                        "`BindingResources::ImageSampler` provided, but descriptor type is not {}",
                        "`CombinedImageSampler`",
                    ))?
                }
                let count = __variant_some!(ShaderResourceCount::Static = binding.count)
                    .unwrap();
                if img_samplers.len() != count as usize
                {
                    Err(err!(
                        "pipeline binding count `{count}` is not the same as `BindingResource::Image` count",
                    ))?
                }
                let mut err = None;
                let mut image_infos = FixedVec32::with_capacity_in(
                    img_samplers.len() as u32,
                    alloc,
                ).unwrap();
                let queue_family_index = self.commands
                    .command_buffer().pool()
                    .queue().family_index();
                let mut cache = self.commands.command_buffer_mut()
                    .state_cache.take().unwrap();
                let stage = binding.execution_model.into();
                let access = vk::AccessFlags2::SHADER_READ
                    | vk::AccessFlags2::SHADER_WRITE;
                image_infos.extend(img_samplers
                    .iter()
                    .enumerate()
                    .map_while(|(i, img)| {
                        if !img
                            .image_view
                            .image()
                            .usage()
                            .contains(ImageUsages::SAMPLED)
                        {
                            err = Some(err!(
                                "image at index `{i}` cannot be used as a sampled image",
                            ));
                            None?
                        }
                        unsafe {
                            cache.insert_image(
                                img.image_view.image().clone(),
                                ImageState {
                                    stage,
                                    access,
                                    queue_family_index,
                                    layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                                },
                                img.image_view.subresource_range(),
                                &self.commands.command_buffer().tmp_alloc,
                            );
                        }
                        cache.samplers
                            .insert(img.sampler.clone());
                        cache.image_views
                            .insert(img.image_view.clone());
                        Some(vk::DescriptorImageInfo {
                            sampler: img.sampler.handle(),
                            image_view: img.image_view.handle(),
                            image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                        })
                    }));
                self.commands.command_buffer_mut()
                    .state_cache = Some(cache);
                if let Some(err) = err {
                    Err(err)?
                }
                let write = vk::WriteDescriptorSet::default()
                    .dst_binding(binding.binding)
                    .dst_array_element(0)
                    .descriptor_type(binding.ty.into())
                    .image_info(&image_infos);
                let device = self.commands.command_buffer().device();
                unsafe {
                    device.functions()
                        .cmd_push_descriptor_set(
                            self.commands.command_buffer().handle(),
                            self.commands.bind_point(),
                            layout.handle(),
                            binding.set,
                            &[write],
                        );
                }
            },
            BindingResources::InlineUniformBlock(_) => {
                Err(err!(
                    "`BindingResource::InlineUniformBlock` cannot be pushed to a command buffer",
                ))?
            },
        }
        let status = self.commands.descriptor_status_mut()
            .iter_mut()
            .enumerate_u32()
            .find_map(|(set_index, s)| (set_index == set)
                .then(||
                    s.iter_mut().find(|b| b.binding == binding.binding)
                        .unwrap()
                )
            )
            .unwrap();
        status.is_bound = true;
        Ok(())
    }

    /// Binds descriptor sets to the command buffer.
    ///
    /// # Valid usage
    /// - A pipeline **must** be currently bound.
    /// - For each [`DescriptorSet`] in `sets`:
    ///     - the set **must** have been allocated using the current pipeline's
    ///       [`PipelineLayout`], and
    ///     - the calculated set index from `first_set` + the index of the set within `sets`
    ///       **must** be equal to [`DescriptorSet::set_index`].
    pub fn bind_descriptor_sets(
        &mut self,
        first_set: u32,
        sets: &'a [&'a DescriptorSet],
    ) -> Result<(), Error> {
        let layout = self.commands
            .pipeline_layout()
            .ok_or_else(|| err!("no pipeline bound"))?
            .clone();
        let alloc = self.commands.allocator();
        let mut handles = FixedVec32
            ::with_capacity_in(sets.len() as u32,
            alloc
        ).unwrap();
        for (i, &set) in sets
            .iter()
            .enumerate_u32()
        {
            let set_index = first_set + i;
            if layout.id() != set.pipeline_layout().id() {
                Err(err!(
                    "desriptor set at index `{i}` was not allocated with the `PipelineLayout` {}",
                    "of the currently bound pipeline",
                ))?
            }
            if set.set_index() != set_index {
                Err(err!(
                    "descriptor set at index `{i}` has a different `set_index` `{}` from the calculated index `{set_index}`",
                    set.set_index(),
                ))?
            }
            handles.push(set.handle());
            self.commands.push_descriptor_set(set.clone());
            for binding in self.commands
                .descriptor_status_mut()[set_index as usize]
                .iter_mut()
            {
                binding.is_bound = true;
            }
        }
        let command_buffer = self.commands.command_buffer();
        unsafe {
            command_buffer
                .device()
                .functions()
                .cmd_bind_descriptor_sets(
                    command_buffer.handle(), 
                    self.commands.bind_point(),
                    layout.handle(),
                    first_set, &handles, &[]
                );
        }
        Ok(())
    }
   
    /// Updates the values of push constants.
    ///
    /// # Valid usage
    /// - A pipeline **must** be currently bound.
    /// - `offset` **must** be a multiple of `4`.
    /// - `values.len()` **must** be multiple of `4` and it **must** not be zero.
    /// - `offset + values.len()` **must** be less than [`max_push_constants_size`].
    ///
    /// [`max_push_constants_size`]: GpuLimits::max_push_constants_size
    pub fn push_constants(
        &self,
        offset: u32,
        values: &[u8],
    ) -> Result<(), Error> {
        let layout = self.commands
            .pipeline_layout()
            .ok_or_else(|| err!("no pipeline bound"))?
            .clone();
        if !offset.is_multiple_of(4) {
            Err(err!(
                "`offset` is not a multiple of `4`",
            ))?
        }
        if !values.len().is_multiple_of(4) {
            Err(err!(
                "`bytes.len()` is not a multiple of `4`",
            ))?
        }
        if values.is_empty() {
            Err(err!(
                "`bytes.len()` is zero"
            ))?
        }
        let command_buffer = self
            .commands
            .command_buffer();
        let max_size = command_buffer
            .device()
            .gpu_info()
            .limits
            .max_push_constants_size();
        if offset + values.len() as u32 > max_size {
            Err(err!(
                "`offset + bytes.len()` is greater than `max_push_constant_size` {max_size}",
            ))?
        }
        let byte_end = offset + values.len() as u32;
        let mut stage_flags = vk::ShaderStageFlags::empty();
        for pc in layout.push_constant_ranges() {
            if offset < pc.offset + pc.size &&
                pc.offset < byte_end
            {
                stage_flags |= pc.execution_model.into();
            }
        }
        unsafe {
            command_buffer
                .device()
                .functions()
                .cmd_push_constants(
                    command_buffer.handle(),
                    layout.handle(),
                    stage_flags,
                    offset,
                    values,
                );
        }
        Ok(())
    }
}
