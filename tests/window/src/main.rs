use leimu::{
    DescribeResult,
    mem::arena::Arena,
    raw_window_handle::HasDisplayHandle,
    include_spirv,
    pipeline_state,
};

use cwinit::{run_app, Event, winit};

use winit::{window, event::{self, WindowEvent}};

fn main() -> Result<(), leimu::Error> {
    env_logger::init();
    if let Some(res) = run_app::<_, leimu::Error>(async |mut event_loop| {
        let instance = leimu::Instance
            ::new_in_display(
                event_loop.display_handle().expect("failed to get display handle")
                    .as_raw()
            )?;
        let window = event_loop.create_window(window::WindowAttributes::default()
            .with_title("test")
            .with_min_inner_size(winit::dpi::PhysicalSize::new(1, 1))
        ).describe_err("failed to create window")?;
        let surface = instance.create_surface(Some("test surface"), &window)?;
        let suitable_gpus = instance
            .find_suitable_gpus(leimu::DeviceAttributes {
                required_features: leimu::Features::from_iter([
                    leimu::vk_khr::swapchain::require(),
                    leimu::vk_10::shader_int64::require(),
                    leimu::vk_10::sample_rate_shading::require(),
                    leimu::vk_12::scalar_block_layout::require(),
                    leimu::vk_12::shader_buffer_int64_atomics::require(),
                    leimu::vk_13::subgroup_size_control::require(),
                ]),
            })?;
        let gpu = suitable_gpus.gpus()
            .find(|gpu| gpu.gpu_type == leimu::GpuType::Discrete)
            .unwrap_or(suitable_gpus.get_gpu(0));
        let present_family = suitable_gpus
            .get_gpu_present_support(gpu.index, &surface)
            .next().unwrap();
        let device = suitable_gpus.create_device(
            gpu.index,
            [leimu::DeviceQueueAttributes {
                queue_family_index: present_family.index,
                queue_priorities: vec![1.0],
                queue_tags: vec!["present queue"],
            }],
            [],
        )?;
        let compute_module = device.create_shader_module(
            leimu::ShaderModuleAttributes {
                tag: Some("compute shader"),
                spirv: include_spirv!("../comp.spv"),
            },
            None,
        )?;
        let _ = device.create_pipeline_layout(
            leimu::PipelineLayoutAttributes {
                tag: Some("compute layout"),
                ty: leimu::PipelineLayoutType
                    ::compute(compute_module.create_stage(leimu::ShaderStageAttributes
                        ::from_entry_point(leimu::EntryPoint::compute("main"))
                    )?)?,
                set_attributes: &[],
                binding_attributes: &[],
            },
            None,
        ).describe_err("failed to create pipeline layout")?;
        let pipeline_layout = device.create_pipeline_layout(
            leimu::PipelineLayoutAttributes {
                tag: Some("graphics layout"),
                ty: leimu::PipelineLayoutType::vertex(
                    device.create_shader_module(
                        leimu::ShaderModuleAttributes {
                            tag: None,
                            spirv: include_spirv!("../vert.spv"),
                        },
                        None
                    )?.create_stage(leimu::ShaderStageAttributes
                        ::from_entry_point(leimu::EntryPoint::vertex("main"))
                        .specialization_entries(&[
                            leimu::SpecializationEntry {
                                spec_id: 0,
                                value: leimu::SpecializationValue::U32(2),
                            },
                        ]
                    )
                    )?,
                    Some(device.create_shader_module(
                        leimu::ShaderModuleAttributes {
                            tag: None,
                            spirv: include_spirv!("../frag.spv")
                        },
                        None
                    )?.create_stage(leimu::ShaderStageAttributes
                        ::from_entry_point(leimu::EntryPoint::fragment("main")))?,
                    )
                )?,
                set_attributes: &[],
                binding_attributes: &[]
            },
            None
        ).describe_err("failed to create graphics layout")?;
        let pipeline = device.create_vertex_pipeline(
            leimu::VertexPipelineAttributes {
                tag: Some("vertex pipeline"),
                vertex_stage_attributes: Some(leimu::ShaderStagePipelineAttributes {
                    subgroup_size_control: Some(leimu::ShaderSubgroupSizeControl::Varying),
                    ..Default::default()
                }),
                fragment_stage_attributes: Some(leimu::ShaderStagePipelineAttributes {
                    subgroup_size_control: Some(leimu::ShaderSubgroupSizeControl::Varying),
                    ..Default::default()
                }),
                render_formats: leimu::PipelineAttachmentFormats {
                    view_mask: None,
                    color: &[leimu::Format::B8g8r8a8_Srgb],
                    ..Default::default()
                },
                initial_state: leimu::VertexPipelineState::default()
                    .color_blend_equation(pipeline_state::ColorBlendEquation::new(
                        &[leimu::ColorBlendEquation {
                            src_color_blend_factor: leimu::BlendFactor::SrcAlpha,
                            dst_color_blend_factor: leimu::BlendFactor::OneMinusSrcAlpha,
                            color_blend_op: leimu::BlendOp::Add,
                            src_alpha_blend_factor: leimu::BlendFactor::One,
                            dst_alpha_blend_factor: leimu::BlendFactor::OneMinusSrcAlpha,
                            alpha_blend_op: leimu::BlendOp::Add,
                        }]
                    ), false)
                    .color_blend_enable(pipeline_state::ColorBlendEnable::new(&[true]),
                        false
                    ).color_write_mask(pipeline_state::ColorWriteMask::new(
                        &[leimu::ColorComponents::RGBA]
                    ), false).vertex_input(
                        pipeline_state::VertexInput {
                            bindings: leimu::sorted![leimu::VertexInputBindingDescription {
                                binding: 0,
                                stride: 32,
                                input_rate: leimu::VertexInputRate::Vertex,
                                divisor: 1,
                            }],
                            attributes: leimu::sorted![
                                leimu::VertexInputAttributeDescription {
                                    location: 0,
                                    binding: 0,
                                    format: leimu::Format::R32g32b32_Sfloat,
                                    offset: 0,
                                },
                                leimu::VertexInputAttributeDescription {
                                    location: 1,
                                    binding: 0,
                                    format: leimu::Format::R32g32b32_Sfloat,
                                    offset: 0,
                                },
                                leimu::VertexInputAttributeDescription {
                                    location: 2,
                                    binding: 0,
                                    format: leimu::Format::R32g32_Sfloat,
                                    offset: 16,
                                },
                            ]
                        },
                        false
                    ),
                min_sample_shading: Some(1.0),
                vertex_input_binding_stride_dynamic: false,
            },
            &pipeline_layout,
            None
        ).describe_err("failed to create vertex pipeline")?;
        let present_queue = device.get_queue("present queue").unwrap();
        let swapchain = device.create_swapchain(
            Some("swapchain"),
            surface,
            present_queue.clone(),
        )?;
        let command_pool = device.create_command_pool(
            Some("main command pool"),
            present_queue.clone(),
        )?;
        let mut command_buffer = command_pool
            .allocate_command_buffer()?
            .with_tag("render pass command buffer");
        let tmp_arena = Arena
            ::with_fallback(1 << 16)
            .unwrap();
        while event_loop.poll().await {
            match event_loop.event() {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::Resized(new_size) => {
                        swapchain.update(&mut leimu::PresentParameters {
                            window_width: new_size.width,
                            window_height: new_size.height,
                            desired_image_count: 3,
                            force_recreate: true,
                            clip: true,
                            select_surface_format: &mut |formats| {
                                formats.iter()
                                    .enumerate()
                                    .find_map(|(i, format)|
                                        if format.color_space == leimu::ColorSpace::SRGB_NONLINEAR_KHR
                                            && format.format == leimu::Format::B8g8r8a8_Srgb
                                        {
                                            Some(i)
                                        } else {
                                            None
                                        }
                                    ).unwrap_or(0)
                            },
                            select_composite_alpha: &mut |_| leimu::CompositeAlphaBit::Opaque
                        })?;
                        continue;
                    },
                    WindowEvent::CloseRequested => break,
                    WindowEvent::RedrawRequested => {},
                    _ => continue,
                },
                _ => continue,
            }
            if let Event::WindowEvent {
                event: event::WindowEvent::CloseRequested, ..
            } = event_loop.event() {
                break;
            }
            window.request_redraw();
            let swapchain_image = match swapchain.acquire_next_image(
                std::time::Duration::from_secs_f32(1.0),
                None
            )? {
                leimu::AcquireImageResult::Ok(image) => image,
                leimu::AcquireImageResult::Suboptimal(image) => image,
                _ => continue,
            };
            let mut recorder = command_buffer.start_recording(
                leimu::duration_from_secs(1.0),
            )?;
            let extent = swapchain_image.extent();
            let pass = recorder.render_pass(
                leimu::RenderPassAttributes {
                    tag: Some("clear pass"),
                    render_area: leimu::RenderArea {
                        width: extent.width,
                        height: extent.height,
                        ..Default::default()
                    },
                    color_attachments: &[leimu::ColorAttachment::new(
                        &swapchain_image,
                        None,
                        leimu::AttachmentLoadOp::Clear,
                        leimu::AttachmentStoreOp::Store,
                        Some(leimu::ClearColorValue::F32([
                            1.0,
                            35.0 / 255.0,
                            82.0 / 255.0,
                            1.0,
                        ]))
                    )?],
                    depth_stencil_attachment: leimu::DepthStencilAttachment::none(),
                    ..Default::default()
                },
                Some(&tmp_arena),
            )?;
            pass.finish();
            recorder.finish();
            device.poll([&mut command_buffer], Some(&tmp_arena))?;
            unsafe {
                tmp_arena.clear();
            }
        }
        Ok(())
    }) {
        res?
    }
    Ok(())
}
