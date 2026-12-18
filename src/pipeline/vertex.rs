use core::{
    slice,
    num::NonZeroU32,
    ptr::NonNull,
    str,
    alloc,
};

use tuhka::vk;

use crate::*;
use mem::alloc_vec::FixedVec32;
use mem::pack::pack_block;
use sync::atomic::AtomicU64;

super::make_state! {
    /// Specifies the initial state of a traditional vertex pipeline and whether each state is
    /// dynamic.
    ///
    /// # Valid usage
    /// - If a state is dynamic, its [dynamic state] **must** be [supported].
    ///
    /// [dynamic state]: DynamicState
    /// [supported]: Device::is_enum_supported
    #[derive(Clone, Default)]
    pub struct VertexPipelineState<'a> {
        // vertex input
        vertex_input: VertexInput,
        // input assembly
        [primitive_topology: PrimitiveTopology => topology: PrimitiveTopology],
        [primitive_restart_enable: PrimitiveRestartEnable => enable: bool],
        // rasterization
        [depth_clamp_enable: DepthClampEnable => enable: bool],
        [rasterizer_discard_enable: RasterizerDiscardEnable => enable: bool],
        [polygon_mode: PolygonMode => mode: PolygonMode],
        [cull_mode: CullMode => mode: CullMode],
        [front_face: FrontFace => front_face: FrontFace],
        [depth_bias_enable: DepthBiasEnable => enable: bool],
        depth_bias: DepthBias,
        [line_width: LineWidth => line_width: f32],
        // line rasterization
        [line_rasterization_mode: LineRasterizationMode => mode: LineRasterizationMode],
        [line_stipple_enable: LineStippleEnable => enable: bool],
        line_stipple: LineStipple,
        // multisample
        [rasterization_samples: RasterizationSamples => sample_count: SampleCountBit],
        [sample_mask: SampleMask => mask: Option<[u32; 2]>],
        [alpha_to_coverage_enable: AlphaToCoverageEnable => enable: bool],
        [alpha_to_one_enable: AlphaToOneEnable => enable: bool],
        // depth/stencil
        [depth_test_enable: DepthTestEnable => enable: bool],
        [depth_write_enable: DepthWriteEnable => enable: bool],
        [depth_compare_op: DepthCompareOp => op: CompareOp],
        [stencil_test_enable: StencilTestEnable => enable: bool],
        stencil_op: StencilOp,
        stencil_compare_mask: StencilCompareMask,
        stencil_write_mask: StencilWriteMask,
        stencil_reference: StencilReference,
        [depth_bounds_test_enable: DepthBoundsTestEnable => enable: bool],
        depth_bounds: DepthBounds,
        // color blend
        [logic_op_enable: LogicOpEnable => enable: bool],
        [logic_op: LogicOp => op: LogicOp],
        <color_blend_equation: ColorBlendEquation<'a, 'static> => equations: &'a [ColorBlendEquation]>,
        <color_blend_enable: ColorBlendEnable<'a, 'static> => enables: &'a [bool]>,
        <color_write_mask: ColorWriteMask<'a, 'static> => masks: &'a [ColorComponents]>,
        [blend_constants: BlendConstants => constants: [f32; 4]],
    }

    /// Specifies the initial state of traditional vertex pipeline.
    #[derive(Clone)]
    pub struct VertexPipelineStateOwned { ... }
}

/// Specifies parameters for [`VertexPipeline`] creation.
///
/// This **can** be used to create a [`VertexPipeline`] with [`Device::create_vertex_pipeline`].
#[derive(Default, Clone)]
pub struct VertexPipelineAttributes<'a> {
    /// An optional debug of the pipeline.
    pub tag: Option<&'a str>, 
    /// Specifies additional attributes for the vertex stage of the pipeline.
    pub vertex_stage_attributes: Option<ShaderStagePipelineAttributes>,
    /// Specifies additional attributes for the fragment stage of the pipeline.
    pub fragment_stage_attributes: Option<ShaderStagePipelineAttributes>,
    /// Specifies the formats of attachments in the pipeline.
    pub render_formats: PipelineAttachmentFormats<'a>,
    /// Specifies the initial state of this pipeline.
    pub initial_state: VertexPipelineState<'a>,
    /// This specifies how many unique samples to process per fragment.
    ///
    /// When this is `Some`, the fragment shader is invoked at least
    /// `(min_sample_shading * sample_count).ceil().max(1.0)` times.
    ///
    /// A `None` value is equivalent to `Some(0.0)`.
    ///
    /// # Valid usage
    /// - If this `Some`:
    ///     - the [`vk_10::sample_rate_shading`] feature **must** be enabled, and
    ///     - the value **must** be in the range `0.0..=1.0`
    ///
    /// [Sample Shading]: https://docs.vulkan.org/spec/latest/chapters/primsrast.html#primsrast-sampleshading
    pub min_sample_shading: Option<f32>,
    /// Specifies whether to add the [`VertexInputBindingStride`] dynamic state.
    ///
    /// [`VertexInputBindingStride`]: DynamicState::VertexInputBindingStride
    pub vertex_input_binding_stride_dynamic: bool,
}

impl VertexPipelineAttributes<'_> {

    /// Calculates how much extra (CPU) memory the created [`VertexPipeline`] will allocate.
    ///
    /// Note that this does not count the size of [`Self::initial_state`].
    pub fn calculate_allocation_size(&self) -> usize {
        size_of::<Inner>()
        + self.tag.map(|t| t.len()).unwrap_or(0)
        + size_of_val(self.render_formats.color)
    }
}

struct Inner {
    device: Device,
    tag: Option<NonNull<[u8]>>,
    ref_count: AtomicU64,
    handle: vk::Pipeline,
    initial_state: VertexPipelineStateOwned,
    dynamic_states: PipelineDynamicStates,
    color_formats: NonNull<[Format]>,
    depth_format: Format,
    stencil_format: Format,
    view_mask: Option<NonZeroU32>,
    layout: PipelineLayout,
    deny_non_zero_first_instance: bool,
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

    #[inline]
    fn drop(&mut self) {
        self.device.use_allocation_callbacks(|cb| unsafe {
            self.device.functions()
                .destroy_pipeline(
                    self.handle,
                    cb,
                );
        });
        if let Some(tag) =  self.tag {
            let tag = unsafe {
                str::from_utf8_unchecked(tag.as_ref())
            };
            log::trace!("destroyed `VertexPipeline` `{tag}`");
        }
    }
}

/// A traditional vertex shader based graphics pipeline.
///
/// To create this pipeline, use [`Device::create_vertex_pipeline`].
#[must_use]
pub struct VertexPipeline {
    inner: NonNull<Inner>,
    alloc: AnyAllocator,
}

__ref_counted!(VertexPipeline);

unsafe impl Send for VertexPipeline {}
unsafe impl Sync for VertexPipeline {}

impl VertexPipeline {

    pub(crate) fn new(
        device: Device,
        attributes: VertexPipelineAttributes<'_>,
        pipeline_layout: PipelineLayout,
        cache: Option<PipelineCache>,
        alloc: AnyAllocator,
        tmp_alloc: &impl Allocator,
    ) -> Result<Self, GraphicsPipelineError> {
        if let Some(tag) = attributes.tag {
            log::trace!("validating `VertexPipeline` `{tag}`");
        }
        let PipelineLayoutTypeInner::Vertex { vertex, fragment } = pipeline_layout
            .ty()
            .inner()
        else {
            return Err(GraphicsPipelineError::MismatchedPipelineLayoutType {
                expected: "vertex"
            });
        };
        let mut specialization_map_entries = FixedVec32::<
            Box<[vk::SpecializationMapEntry], _>, _
        >::with_capacity_in(
            2,
            tmp_alloc
        ).unwrap();
        let mut specialization_data = FixedVec32::<Box<[[u8; 8]], _>, _>::with_capacity_in(
            2,
            tmp_alloc
        ).unwrap();
        let mut specialization_infos = FixedVec32::<vk::SpecializationInfo, _>::with_capacity_in(
            2,
            tmp_alloc,
        ).unwrap();
        let mut required_subgroup_size = FixedVec32::with_capacity_in(
            2,
            tmp_alloc,
        ).unwrap();
        let mut shader_stage_infos = FixedVec32::with_capacity_in(
            2,
            tmp_alloc
        ).unwrap();
        for (stage, attr) in [(vertex, &attributes.vertex_stage_attributes)]
            .into_iter()
            .chain(fragment.iter().map(|s| (s, &attributes.fragment_stage_attributes)))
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
            let spec_map_entries: *const _ = specialization_map_entries.push_mut(spec_map_entries);
            let spec_data: *const _ = specialization_data.push_mut(spec_data);
            let specialization_info: *const _ = specialization_infos.push_mut(vk::SpecializationInfo::default()
                // SAFETY: `FixedVec` doesn't reallocate
                .map_entries(unsafe { &*spec_map_entries })
                // SAFETY: `FixedVec` doesn't reallocate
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
                            Err(GraphicsPipelineError::ShaderSubgroupSizeControlWithoutFeature)?
                        }
                        flags |= vk::PipelineShaderStageCreateFlags::ALLOW_VARYING_SUBGROUP_SIZE;
                    },
                    Some(ShaderSubgroupSizeControl::Required { subgroup_size }) => {
                        let props = device
                            .get_feature(vk_13::subgroup_size_control::NAME)
                            .ok_or(GraphicsPipelineError::ShaderSubgroupSizeControlWithoutFeature)?;
                        if !props.required_subgroup_size_stages
                            .contains(stage.entry_point().execution_model.into())
                        {
                            Err(GraphicsPipelineError::UnsupportedRequiredSubgroupSize {
                                execution_model: stage.entry_point().execution_model,
                            })?
                        }
                        if !(props.min_subgroup_size..=props.max_subgroup_size)
                            .contains(&subgroup_size)
                        {
                            Err(GraphicsPipelineError::InvalidRequiredRequiredSubgroupSize {
                                required_size: subgroup_size,
                                min_size: props.min_subgroup_size,
                                max_size: props.max_subgroup_size
                            })?
                        }
                        let required: *mut _ = required_subgroup_size.push_mut(
                            vk::PipelineShaderStageRequiredSubgroupSizeCreateInfo::default()
                                .required_subgroup_size(subgroup_size)
                        );
                        // SAFETY: `FixedVec` doesn't reallocate
                        info = info.push_next(unsafe { &mut *required });
                    },
                }
            } 
            shader_stage_infos.push(info);
        }
        let mut vk_dynamic_states = FixedVec32::with_capacity_in(
            DynamicState::VARIANT_COUNT as u32 + 2,
            tmp_alloc,
        ).unwrap();
        vk_dynamic_states.extend([
            vk::DynamicState::VIEWPORT_WITH_COUNT,
            vk::DynamicState::SCISSOR_WITH_COUNT,
        ]);
        let mut dynamic_states = FixedVec32::with_capacity_in(
            DynamicState::VARIANT_COUNT as u32,
            tmp_alloc,
        ).unwrap();
        if attributes.vertex_input_binding_stride_dynamic {
            dynamic_states.push(DynamicState::VertexInputBindingStride);
            vk_dynamic_states.push(vk::DynamicState::VERTEX_INPUT_BINDING_STRIDE);
        }
        let initial_state = attributes.initial_state;
        let mut ctx = PipelineStateContext {
            inner: PipelineStateContextInner::Static,
            color_attachment_count: attributes.render_formats.color.len() as u32,
            line_rasterization_mode: initial_state.line_rasterization_mode.0.mode,
            stippled_lines: initial_state.line_stipple_enable.0.enable,
            vertex_input_variables: vertex.inputs(),
            deny_non_zero_first_instance: false,
        };
        macro_rules! check_state {
            ($state:ident => $not_dynamic:block
            ) => {
                {
                    initial_state.$state.0.check_validity(
                        &device,
                        &mut ctx,
                    ).map_err(|err| GraphicsPipelineError::StateValidationFailed(
                        initial_state.$state.0.kind(),
                        err,
                    ))?;
                }
                if !initial_state.$state.1
                {
                    let $state = &initial_state.$state.0;
                    $not_dynamic
                } else {
                    let kind = initial_state.$state.0.kind();
                    if !device.is_enum_supported(kind) {
                        Err(GraphicsPipelineError::DynamicStateNotSupported {
                            kind,
                        })?
                    }
                    vk_dynamic_states.push(kind.into());
                    dynamic_states.push(kind);
                }
            };
        }
        let mut binding_desc = None;
        let mut attr_desc = None;
        let mut divisors = None;
        let mut divisor_info = None;
        let mut vertex_input_state = vk::PipelineVertexInputStateCreateInfo::default();
        check_state!(vertex_input => {
            let vertex_binding_desc = binding_desc.insert(FixedVec32::with_capacity_in(
                vertex_input.bindings.len(),
                tmp_alloc
            ).unwrap());
            let vertex_attr_desc = attr_desc.insert(FixedVec32::with_capacity_in(
                vertex_input.attributes.len(),
                tmp_alloc
            ).unwrap());
            let mut divisors = if vertex_input.bindings
                .iter()
                .any(|b| b.divisor != 1)
            {
                Some(divisors.insert(FixedVec32::with_capacity_in(
                    vertex_input.bindings.len(),
                    tmp_alloc,
                ).unwrap()))
            } else {
                None
            };
            for binding in &vertex_input.bindings {
                vertex_binding_desc.push(vk::VertexInputBindingDescription::default()
                    .binding(binding.binding)
                    .stride(binding.stride)
                    .input_rate(binding.input_rate.into())
                );
                if let Some(div) = divisors.as_mut() {
                    div.push(vk::VertexInputBindingDivisorDescription::default()
                        .binding(binding.binding)
                        .divisor(binding.divisor)
                    );
                }
            }
            for attr in &vertex_input.attributes {
                vertex_attr_desc.push(vk::VertexInputAttributeDescription::default()
                    .location(attr.location)
                    .binding(attr.binding)
                    .format(attr.format.into())
                    .offset(attr.offset)
                );
            }
            vertex_input_state = vk::PipelineVertexInputStateCreateInfo::default()
                .vertex_binding_descriptions(vertex_binding_desc)
                .vertex_attribute_descriptions(vertex_attr_desc);
            if let Some(div) = divisors {
                let div = divisor_info.insert(vk::PipelineVertexInputDivisorStateCreateInfo::default()
                    .vertex_binding_divisors(div)
                );
                vertex_input_state = vertex_input_state.push_next(div)
            }
        });
        let mut input_assembly_state = vk::PipelineInputAssemblyStateCreateInfo::default();
        check_state!(
            primitive_topology => {
                input_assembly_state.topology = primitive_topology.topology.into();
            }
        );
        check_state!(
            primitive_restart_enable => {
                input_assembly_state = input_assembly_state
                    .primitive_restart_enable(primitive_restart_enable.enable);
            }
        );
        let mut rasterization_state = vk::PipelineRasterizationStateCreateInfo::default();
        check_state!(depth_clamp_enable => {
            rasterization_state = rasterization_state
                .depth_clamp_enable(depth_clamp_enable.enable);
        });
        check_state!(rasterizer_discard_enable => {
            rasterization_state = rasterization_state.rasterizer_discard_enable(
                rasterizer_discard_enable.enable
            );
        });
        check_state!(polygon_mode => {
            rasterization_state.polygon_mode = polygon_mode.mode.into();
        });
        check_state!(cull_mode => {
            rasterization_state.cull_mode = cull_mode.mode.into();
        });
        check_state!(front_face => {
            rasterization_state.front_face = front_face.front_face.into();

        });
        check_state!(depth_bias_enable => {
            rasterization_state = rasterization_state.depth_bias_enable(depth_bias_enable.enable);
        });
        check_state!(depth_bias => {
            rasterization_state.depth_bias_constant_factor = depth_bias.constant_factor;
            rasterization_state.depth_bias_clamp = depth_bias.clamp;
            rasterization_state.depth_bias_slope_factor = depth_bias.slope_factor;
        });
        check_state!(line_width => {
            rasterization_state.line_width = line_width.line_width;
        });
        let mut line_rasterization_state = vk::PipelineRasterizationLineStateCreateInfo::default();
        check_state!(line_rasterization_mode => {
            line_rasterization_state.line_rasterization_mode = line_rasterization_mode.mode.into();
        });
        check_state!(line_stipple_enable => {
            line_rasterization_state = line_rasterization_state.stippled_line_enable(line_stipple_enable.enable);
        });
        check_state!(line_stipple => {
            line_rasterization_state.line_stipple_factor = line_stipple.factor;
            line_rasterization_state.line_stipple_pattern = line_stipple.pattern;
        });
        rasterization_state = rasterization_state.push_next(&mut line_rasterization_state);
        let mut multisample_state = vk::PipelineMultisampleStateCreateInfo::default();
        check_state!(rasterization_samples => {
            multisample_state.rasterization_samples = rasterization_samples.sample_count.into();
        });
        if let Some(min_sample_shading) = attributes.min_sample_shading {
            if !device.is_feature_enabled(vk_10::sample_rate_shading::NAME) {
                Err(GraphicsPipelineError::SampleRateShadingNotEnabled)?
            }
            if !(0.0..=1.0).contains(&min_sample_shading) {
                Err(GraphicsPipelineError::MinSampleShadingNotInRange(min_sample_shading))?
            }
            multisample_state.sample_shading_enable = vk::TRUE;
            multisample_state.min_sample_shading = min_sample_shading;
        }
        check_state!(sample_mask => {
            if let Some(mask) = &sample_mask.mask {
                multisample_state = multisample_state.sample_mask(mask);
            }
        });
        check_state!(alpha_to_coverage_enable => {
            multisample_state = multisample_state.alpha_to_coverage_enable(alpha_to_coverage_enable.enable);
        });
        check_state!(alpha_to_one_enable => {
            multisample_state = multisample_state.alpha_to_one_enable(alpha_to_one_enable.enable);
        });
        let mut depth_stencil_state = vk::PipelineDepthStencilStateCreateInfo::default();
        check_state!(depth_test_enable => {
            depth_stencil_state = depth_stencil_state.depth_test_enable(depth_test_enable.enable);
        });
        check_state!(depth_write_enable => {
            depth_stencil_state = depth_stencil_state.depth_write_enable(depth_write_enable.enable);
        });
        check_state!(depth_compare_op => {
            depth_stencil_state.depth_compare_op = depth_compare_op.op.into();
        });
        check_state!(depth_bounds_test_enable => {
            depth_stencil_state = depth_stencil_state.depth_bounds_test_enable(depth_bounds_test_enable.enable);
        });
        check_state!(stencil_test_enable => {
            depth_stencil_state = depth_stencil_state.stencil_test_enable(stencil_test_enable.enable);
        });
        check_state!(stencil_op => {
            let front = stencil_op.front.unwrap();
            depth_stencil_state.front.fail_op = front.fail_op.into();
            depth_stencil_state.front.pass_op = front.pass_op.into();
            depth_stencil_state.front.depth_fail_op = front.depth_fail_op.into();
            depth_stencil_state.front.compare_op = front.compare_op.into();
            let back = stencil_op.back.unwrap();
            depth_stencil_state.back.fail_op = back.fail_op.into();
            depth_stencil_state.back.pass_op = back.pass_op.into();
            depth_stencil_state.back.depth_fail_op = back.depth_fail_op.into();
            depth_stencil_state.back.compare_op = back.compare_op.into();
        });
        check_state!(stencil_compare_mask => {
            depth_stencil_state.front.compare_mask = stencil_compare_mask.front.unwrap();
            depth_stencil_state.back.compare_mask = stencil_compare_mask.back.unwrap();
        });
        check_state!(stencil_write_mask => {
            depth_stencil_state.front.write_mask = stencil_write_mask.front.unwrap();
            depth_stencil_state.back.write_mask = stencil_write_mask.back.unwrap();
        });
        check_state!(stencil_reference => {
            depth_stencil_state.front.reference = stencil_reference.front.unwrap();
            depth_stencil_state.back.reference = stencil_reference.back.unwrap();
        });
        check_state!(depth_bounds_test_enable => {
            depth_stencil_state = depth_stencil_state.depth_bounds_test_enable(depth_bounds_test_enable.enable);
        });
        check_state!(depth_bounds => {
            depth_stencil_state.min_depth_bounds = depth_bounds.min;
            depth_stencil_state.max_depth_bounds = depth_bounds.max;
        });
        let mut color_blend_state = vk::PipelineColorBlendStateCreateInfo::default();
        check_state!(logic_op_enable => {
            color_blend_state = color_blend_state.logic_op_enable(logic_op_enable.enable);
        });
        check_state!(logic_op => {
            color_blend_state.logic_op = logic_op.op.into();
        });
        let mut blend_attachment_state = FixedVec32::with_len_in(
            attributes.render_formats.color.len() as u32,
            vk::PipelineColorBlendAttachmentState::default(),
            tmp_alloc
        ).unwrap();
        check_state!(color_blend_equation => {
            for (i, eq) in color_blend_equation.equations.iter().enumerate() {
                let state = &mut blend_attachment_state[i];
                state.src_color_blend_factor = eq.src_color_blend_factor.into();
                state.dst_color_blend_factor = eq.dst_color_blend_factor.into();
                state.color_blend_op = eq.color_blend_op.into();
                state.src_alpha_blend_factor = eq.src_alpha_blend_factor.into();
                state.dst_alpha_blend_factor = eq.dst_alpha_blend_factor.into();
                state.alpha_blend_op = eq.alpha_blend_op.into();
            }
        });
        check_state!(color_blend_enable => {
            for (i, &enable) in color_blend_enable.enables.iter().enumerate() {
                let state = &mut blend_attachment_state[i];
                *state = state.blend_enable(enable);
            }
        });
        check_state!(color_write_mask => {
            for (i, &mask) in color_write_mask.components.iter().enumerate() {
                let state = &mut blend_attachment_state[i];
                state.color_write_mask = mask.into();
            }
        });
        check_state!(blend_constants => {
            color_blend_state.blend_constants = blend_constants.constants;
        });
        color_blend_state = color_blend_state.attachments(&blend_attachment_state);
        if attributes.render_formats.depth != Format::Undefined &&
            !attributes.render_formats.depth
                .aspects()
                .contains(ImageAspects::DEPTH)
        {
            Err(GraphicsPipelineError::InvalidDepthFormat(attributes.render_formats.depth))?
        }
        if attributes.render_formats.stencil != Format::Undefined &&
            !attributes.render_formats.stencil
                .aspects()
                .contains(ImageAspects::STENCIL)
        {
            Err(GraphicsPipelineError::InvalidStencilFormat(attributes.render_formats.stencil))?
        }
        let mut rendering_create_info = vk::PipelineRenderingCreateInfo::default()
            .view_mask(attributes.render_formats.view_mask.map_or(0, |m| m.get()))
            .color_attachment_formats(bytemuck::cast_slice(attributes.render_formats.color))
            .depth_attachment_format(attributes.render_formats.depth.into())
            .stencil_attachment_format(attributes.render_formats.stencil.into());
        let tess_state = vk::PipelineTessellationStateCreateInfo::default();
        let viewport_state = vk::PipelineViewportStateCreateInfo::default();
        let dynamic_state = vk::PipelineDynamicStateCreateInfo::default()
            .dynamic_states(&vk_dynamic_states);
        let create_info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&shader_stage_infos)
            .vertex_input_state(Some(&vertex_input_state))
            .input_assembly_state(Some(&input_assembly_state))
            .tessellation_state(Some(&tess_state))
            .viewport_state(Some(&viewport_state))
            .rasterization_state(Some(&rasterization_state))
            .multisample_state(Some(&multisample_state))
            .depth_stencil_state(Some(&depth_stencil_state))
            .color_blend_state(Some(&color_blend_state))
            .dynamic_state(Some(&dynamic_state))
            .layout(pipeline_layout.handle())
            .push_next(&mut rendering_create_info);
        let cache = cache
            .as_ref()
            .map(|cache| cache.handle());
        let mut handle = vk::Pipeline::null();
        unsafe {
            device.use_allocation_callbacks(|cb| {
                device.functions()
                    .create_graphics_pipelines(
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
        let deny_non_zero_instance = ctx.deny_non_zero_first_instance;
        drop(shader_stage_infos);
        let mut inner_ptr = NonNull::dangling();
        let mut color_formats_ptr = NonNull::dangling();
        let pack_allocation = util::pack_alloc_maybe_tag::<2, 3>(
            [
                pack_block(&mut inner_ptr, 1).unwrap(),
                pack_block(&mut color_formats_ptr, attributes.render_formats.color.len()).unwrap(),
            ],
            attributes.tag,
            &alloc,
        ).expect("allocation with `alloc` failed");
        assert_eq!(pack_allocation.allocation.0.addr(), inner_ptr.addr());
        if let Some(tag) = attributes.tag {
            log::trace!("created `VertexPipeline` `{tag}`");
        }
        unsafe {
            let color_formats = attributes.render_formats.color;
            color_formats
                .as_ptr()
                .copy_to_nonoverlapping(
                    color_formats_ptr.as_ptr(),
                    color_formats.len()
                );
            inner_ptr.write(Inner {
                device,
                tag: pack_allocation.tag,
                ref_count: AtomicU64::new(1),
                handle,
                initial_state: VertexPipelineStateOwned::new(
                    initial_state,
                    alloc.clone(),
                ).expect("allocation with `alloc` failed"),
                dynamic_states: dynamic_states
                    .into_iter()
                    .collect(),
                color_formats: NonNull::slice_from_raw_parts(
                    color_formats_ptr,
                    color_formats.len()
                ),
                depth_format: attributes
                    .render_formats
                    .depth,
                stencil_format: attributes
                    .render_formats
                    .stencil,
                view_mask: attributes
                    .render_formats
                    .view_mask,
                layout: pipeline_layout,
                deny_non_zero_first_instance: deny_non_zero_instance,
                pack_layout: pack_allocation.allocation.1,
            });
        } 
        Ok(Self {
            inner: inner_ptr,
            alloc,
        })
    }

    #[inline]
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

    /// Returns the initial state of this pipeline.
    ///
    /// This is the state the pipeline will have when it is bound to a command buffer.
    #[inline]
    pub fn initial_state(&self) -> &VertexPipelineStateOwned {
        unsafe {
            &self.inner().initial_state
        }
    }

    /// Returns all dynamic state of the pipeline.
    #[inline]
    pub fn dynamic_state(&self) -> &PipelineDynamicStates {
        unsafe {
            &self.inner().dynamic_states
        }
    }

    /// Returns a slice over the color attachment formats of this this pipeline.
    #[inline]
    pub fn color_formats(&self) -> &[Format] {
        unsafe {
            self.inner().color_formats.as_ref()
        }
    }

    /// Returns the depth format of this pipeline.
    #[inline]
    pub fn depth_format(&self) -> Format {
        unsafe {
            self.inner().depth_format
        }
    }

    /// Returns the depth format of this pipeline.
    #[inline]
    pub fn stencil_format(&self) -> Format {
        unsafe {
            self.inner().stencil_format
        }
    }

    /// Returns the optional view mask specifying which attachments are active during rendering.
    #[inline]
    pub fn view_mask(&self) -> Option<NonZeroU32> {
        unsafe {
            self.inner().view_mask
        }
    }

    #[inline]
    pub(crate) fn handle(&self) -> vk::Pipeline {
        unsafe {
            self.inner().handle
        }
    }

    /// Returns a slice over vertex input variables.
    #[inline]
    pub fn vertex_input_variables(&self) -> &[UserDefinedVariable] {
        let PipelineLayoutTypeInner::Vertex { vertex, .. } =
            (unsafe { self.inner().layout.ty().inner() })
        else {
            unsafe {
                core::hint::unreachable_unchecked()
            }
        };
        vertex.inputs()
    }

    /// Returns whether a non-zero instance is allowed when drawing using this pipeline in its
    /// initial state.
    ///
    /// If the [`supports_non_zero_first_instance`][1] property of
    /// [`vk_14::vertex_attribute_instance_rate_divisor`] is `false` and a vertex binding has the
    /// [`divisor`][2] field set to a value different from one, this will return `true`.
    ///
    /// [1]:
    /// vk_14::vertex_attribute_instance_rate_divisor::Properties::supports_non_zero_first_instance
    /// [2]: VertexInputBindingDescription::divisor
    #[inline]
    pub fn initial_deny_non_zero_first_instance(&self) -> bool {
        unsafe {
            self.inner().deny_non_zero_first_instance
        }
    }
}


