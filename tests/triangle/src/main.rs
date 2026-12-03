use core::{
    array,
    f32::consts::{FRAC_PI_3, PI, TAU},
};

use leimu::{
    mem::arena::Arena,
    raw_window_handle::HasDisplayHandle,
    include_spirv,
    pipeline_state,
};

use cwinit::{run_app, Event, winit::{self, event::WindowEvent}};

use winit::window;

fn hsva_to_srgb_pack32(hue: f32, sat: f32, val: f32) -> u32 {
    let map = |n: f32| -> f32 {
        let k = (n + hue / FRAC_PI_3) % 6.0;
        let ch = val - val * sat * k.min(4.0 - k).clamp(0.0, 1.0);
        if ch <= 0.04045 {
            ch / 12.92
        } else {
            ((ch + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (map(5.0), map(3.0), map(1.0));
    u32::from_le_bytes([
        (r * 255.0) as u8,
        (g * 255.0) as u8,
        (b * 255.0) as u8,
        255u8,
    ])
}

fn main() -> Result<(), leimu::AnyError> {
    env_logger::init();
    if let Some(res) = run_app::<_, leimu::AnyError>(async |mut event_loop| {
        let instance = leimu::Instance
            ::new_in_display(
                &*event_loop,
            )?;
        let window = event_loop.create_window(window::WindowAttributes::default()
            .with_title("test")
            .with_inner_size(winit::dpi::PhysicalSize::new(799, 200))
            .with_min_inner_size(winit::dpi::PhysicalSize::new(1, 1))
            .with_resizable(true)
        )?;
        let surface = instance.create_surface(Some("test surface"), &window)?;
        let suitable_gpus = instance
            .find_suitable_gpus(leimu::DeviceAttributes {
                required_features: leimu::Features::from_iter([
                    leimu::vk_khr::swapchain::require(),
                    leimu::vk_10::shader_int64::require(),
                    leimu::vk_13::subgroup_size_control::require(),
                    leimu::vk_14::push_descriptor::require(),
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
                queue_priorities: &[1.0],
                queue_tags: &["present queue"],
            }],
            [],
        )?;
        let descriptor_pool = device.create_descriptor_pool(
            leimu::DescriptorPoolAttributes {
                tag: Some("descriptor pool"),
                max_sets: 3.try_into().unwrap(),
                pool_sizes: leimu::DescriptorPoolSizes {
                    uniform_buffer: 3.try_into().ok(),
                    ..Default::default()
                }
            },
            None
        )?;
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
                set_attributes: &[/*leimu::PipelineLayoutSetAttributes {
                    set: 0,
                    push_descriptor: true,
                }*/],
                binding_attributes: &[]
            },
            None
        )?;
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
                    ), false),
                min_sample_shading: None,
                vertex_input_binding_stride_dynamic: false,
            },
            &pipeline_layout,
            None
        )?;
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
        let color_buffers: [_; 3] = array::from_fn(|_| {
            device.create_buffer(
                leimu::BufferAttributes {
                    tag: None,
                    size: 16,
                    usage: leimu::BufferUsages::UNIFORM_BUFFER,
                    memory_type: leimu::MemoryType::HostVisiblePreferDeviceLocal,
                },
                None
            )
        });
        let mut color_buffers = color_buffers.into_iter();
        let color_buffers = [
            color_buffers.next().unwrap()?,
            color_buffers.next().unwrap()?,
            color_buffers.next().unwrap()?,
        ];
        let color_descriptors: [_; 3] = array::from_fn(|i| {
            let tag = format!("color descriptor set `{i}`");
            descriptor_pool
                .create_descriptor_set(
                    leimu::DescriptorSetAttributes {
                        tag: Some(&tag),
                        set: 0,
                        bindings: &[leimu::DescriptorBinding {
                            binding: 0,
                            resources: leimu::BindingResources::Buffer(&[
                                leimu::BufferBinding {
                                    buffer: &color_buffers[i],
                                    offset: 0,
                                    range: None,
                                }
                            ]),
                        }]
                    },
                    &pipeline_layout,
                    None,
                    None
                )
        });
        let mut color_descriptors = color_descriptors.into_iter();
        let color_descriptors = [
            color_descriptors.next().unwrap()?
                .result()?,
            color_descriptors.next().unwrap()?
                .result()?,
            color_descriptors.next().unwrap()?
                .result()?,
        ];
        let tmp_arena = Arena
            ::with_fallback(1 << 16)
            .unwrap();
        let mut current_frame = 0;
        let mut hues = [0.0, PI / 3.0, 2.0 * PI / 3.0];
        let sat: f32 = 94.0 / 100.0;
        let val: f32 = 97.0 / 100.0;
        let mut delta_counter = std::time::Instant::now();
        let mut window_size = window.inner_size();
        let mut update_swapchain = true;
        while event_loop.poll().await {
            match event_loop.event() {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::Resized(new_size) => {
                        window_size = new_size;
                        continue;
                    },
                    WindowEvent::CloseRequested => break,
                    WindowEvent::RedrawRequested => {},
                    _ => continue,
                },
                _ => continue,
            }
            if update_swapchain {
                swapchain.update(&mut leimu::PresentParameters {
                    window_width: window_size.width,
                    window_height: window_size.height,
                    desired_image_count: 4,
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
                update_swapchain = false;
            }
            let delta_time = delta_counter
                .elapsed()
                .as_secs_f32();
            delta_counter = std::time::Instant::now();
            color_buffers[current_frame]
                .map(
                    leimu::MapMode::WriteOnly,
                    std::time::Duration::from_secs_f32(1.0),
                    |mut buf| {
                        let mut mapped = buf
                            .write_only_slice(..12)?
                            .try_cast_slice::<u32>()?;
                        mapped.copy_from_slice(&[
                            hsva_to_srgb_pack32(hues[0], sat, val),
                            hsva_to_srgb_pack32(hues[1], sat, val),
                            hsva_to_srgb_pack32(hues[2], sat, val),
                        ]);
                        Ok(())
                    }
                )?;
            window.request_redraw();
            let swapchain_image = match swapchain.acquire_next_image(
                std::time::Duration::from_secs_f32(1.0),
                None
            )? {
                leimu::AcquireImageResult::Ok(image) => image,
                leimu::AcquireImageResult::Suboptimal(image) => {
                    update_swapchain = true;
                    image
                },
                _ => {
                    update_swapchain = true;
                    continue
                },
            };
            let mut recorder = command_buffer.start_recording(
                leimu::duration_from_secs(1.0),
            )?;
            let extent = swapchain_image.extent();
            let mut pass = recorder.render_pass(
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
            pass.bind_vertex_pipeline(&pipeline)?;
            pass.pipeline_commands()
                .bind_descriptor_sets(
                    0,
                    &[&color_descriptors[current_frame]],
                )?;
            /*pass.pipeline_commands()
                .push_resource_binding(
                    0,
                    0,
                    leimu::BindingResources::Buffer(&[leimu::BufferBinding {
                        buffer: &color_buffers[current_frame],
                        offset: 0,
                        range: None,
                    }]),
                )?;*/
            pass.draw(
                3, 1,
                0, 0,
            )?;
            pass.finish();
            recorder.finish();
            device.poll([&mut command_buffer], Some(&tmp_arena))?;
            unsafe {
                tmp_arena.clear();
            }
            current_frame = (current_frame + 1) % 3;
            for hue in &mut hues {
                *hue = (*hue + delta_time) % TAU;
            }
        }
        Ok(())
    }) {
        res?
    }
    Ok(())
}
