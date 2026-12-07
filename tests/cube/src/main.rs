mod cube;

use std::collections::{HashMap, hash_map::Entry};

use std::io::Cursor;

use core::{
    array,
    f32::consts::TAU,
    mem::offset_of,
};

use leimu::{
    mem::arena::Arena,
    include_spirv,
    pipeline_state,
};

use cwinit::{run_app, Event, winit::{self, event::WindowEvent}};

use winit::window;

use glam::camera::lh;

fn duration_secs_f32(secs: f32) -> std::time::Duration {
    std::time::Duration::from_secs_f32(secs)
}

fn main() -> Result<(), leimu::AnyError> {
    cube::assert_no_dup();
    env_logger::init();
    let mut ferris = image::load(
        Cursor::new(include_bytes!("../ferris.png")),
        image::ImageFormat::Png,
    )?;
    ferris.set_color_space(image::metadata::Cicp::SRGB)?;
    let ferris_width = ferris.width();
    let ferris_height = ferris.height();
    let ferris = ferris.to_rgba8().into_raw();
    if let Some(res) = run_app::<_, leimu::AnyError>(async move |mut event_loop| {
        let tmp_alloc = Arena
            ::with_fallback(1 << 16)
            .unwrap();
        let instance = leimu::Instance
            ::new_in_display(
                &*event_loop,
            )?;
        let window = event_loop.create_window(window::WindowAttributes::default()
            .with_title("test")
            .with_inner_size(winit::dpi::PhysicalSize::new(512, 512))
            .with_min_inner_size(winit::dpi::PhysicalSize::new(1, 1))
            .with_resizable(true)
        )?;
        let surface = instance.create_surface(Some("test surface"), &window)?;
        let suitable_gpus = instance
            .find_suitable_gpus(leimu::DeviceAttributes {
                required_features: leimu::Features::from_iter([
                    leimu::vk_khr::swapchain::require(),
                    leimu::vk_10::sampler_anisotropy::require(),
                    leimu::vk_14::push_descriptor::require(),
                    leimu::vk_14::index_type_uint8::require(),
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
                        ::from_entry_point(leimu::EntryPoint::vertex("main")))?,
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
                set_attributes: &[leimu::DescriptorSetLayoutAttributes {
                    set: 0,
                    push_descriptor: true,
                }],
                binding_attributes: &[],
            },
            None
        )?;
        let depth_format = [
            leimu::Format::D32_Sfloat,
            leimu::Format::D16_Unorm,
            leimu::Format::X8_D24_Unorm_Pack32,
        ].into_iter().find(|&format| {
            device.query_format_features_image(format)
                .contains(leimu::FormatFeatures::DEPTH_STENCIL_ATTACHMENT)
        }).ok_or_else(|| leimu::Error::new::<leimu::Error>(None, "no suitable depth format found"))?;
        let create_new_pipeline = |
            format: leimu::Format
        | -> Result<leimu::VertexPipeline, leimu::VertexPipelineError>
        {
            device.create_vertex_pipeline(
                leimu::VertexPipelineAttributes {
                    tag: Some("vertex pipeline"),
                    vertex_stage_attributes: None,
                    fragment_stage_attributes: None,
                    render_formats: leimu::PipelineAttachmentFormats {
                        view_mask: None,
                        color: &[format],
                        depth: depth_format,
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
                        ), false)
                        .vertex_input(
                            pipeline_state::VertexInput {
                                bindings: leimu::sorted![leimu::VertexInputBindingDescription {
                                    stride: size_of::<cube::Vertex>() as u32,
                                    ..Default::default()
                                }],
                                attributes: leimu::sorted![
                                    leimu::VertexInputAttributeDescription {
                                        location: 0,
                                        format: leimu::Format::R32g32b32_Sfloat,
                                        offset: offset_of!(cube::Vertex, pos) as u32,
                                        ..Default::default()
                                    },
                                    leimu::VertexInputAttributeDescription {
                                        location: 1,
                                        format: leimu::Format::R32g32_Sfloat,
                                        offset: offset_of!(cube::Vertex, uv) as u32,
                                        ..Default::default()
                                    },
                                ]
                            },
                            false,
                        ).depth_test_enable(true, false)
                        .depth_compare_op(leimu::CompareOp::Lt, false)
                        .depth_write_enable(true, false)
                        .cull_mode(leimu::CullMode::BACK, false),
                    min_sample_shading: None,
                    vertex_input_binding_stride_dynamic: false,
                },
                &pipeline_layout,
                None
            )
        }; 
        let mut depth_images: Option<[leimu::ImageView; 3]> = None;
        let create_depth_images = |
            extent: leimu::ImageExtent,
            depth_images: &mut Option<[leimu::ImageView; 3]>,
        | -> Result<(), leimu::AnyError> {
            if let Some(depth_images) = &depth_images
                && depth_images[0].image().extent()
                == extent
            {
                return Ok(())
            }
            let images: [_; 3] = array::from_fn(|_| device.create_image(
                leimu::ImageAttributes {
                    format: depth_format,
                    usage: leimu::ImageUsages::DEPTH_STENCIL_ATTACHMENT,
                    extent,
                    ..Default::default()
                },
                None
            ));
            let mut images = images.into_iter();
            let views: [_; 3] = array::from_fn(|_| {
                let image = images.next().unwrap()?;
                image.create_view(
                    Default::default(),
                    None
                )
            });
            let mut views = views.into_iter();
            let views = [
                views.next().unwrap()?,
                views.next().unwrap()?,
                views.next().unwrap()?,
            ];
            *depth_images = Some(views);
            Ok(())
        };
        let mut graphics_pipelines = HashMap::new();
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
        let mvp_buffers: [_; 3] = array::from_fn(|_| {
            device.create_buffer(
                leimu::BufferAttributes {
                    tag: None,
                    size: size_of::<glam::Mat4>() as leimu::DeviceSize,
                    usage: leimu::BufferUsages::UNIFORM_BUFFER,
                    memory_type: leimu::MemoryType::HostVisiblePreferDeviceLocal,
                },
                None
            )
        });
        let mut mvp_buffers = mvp_buffers.into_iter();
        let mvp_buffers = [
            mvp_buffers.next().unwrap()?,
            mvp_buffers.next().unwrap()?,
            mvp_buffers.next().unwrap()?,
        ];
        let vertex_buffer = device.create_buffer(
            leimu::BufferAttributes {
                tag: None,
                size: size_of_val(&cube::VERTICES) as leimu::DeviceSize,
                usage: leimu::BufferUsages::VERTEX_BUFFER,
                memory_type: leimu::MemoryType::HostVisiblePreferDeviceLocal,
            },
            None,
        )?;
        vertex_buffer.map(
            leimu::MapMode::WriteOnly,
            duration_secs_f32(0.0),
            |mut buf| {
                buf.write_only_slice(..)?
                    .try_cast_slice()?
                    .copy_from_slice(&cube::VERTICES);
                Ok(())
            }
        )?;
        let index_buffer = device.create_buffer(
            leimu::BufferAttributes {
                tag: None,
                size: size_of_val(&cube::INDICES) as leimu::DeviceSize,
                usage: leimu::BufferUsages::INDEX_BUFFER,
                memory_type: leimu::MemoryType::HostVisiblePreferDeviceLocal,
            },
            None,
        )?;
        index_buffer.map(
            leimu::MapMode::WriteOnly,
            duration_secs_f32(0.0),
            |mut buf| {
                buf.write_only_slice(..)?
                    .try_cast_slice()?
                    .copy_from_slice(&cube::INDICES);
                Ok(())
            }
        )?;
        let ferris_image = device.create_image(
            leimu::ImageAttributes {
                format: leimu::Format::R8g8b8a8_Srgb,
                usage: leimu::ImageUsages::TRANSFER_DST
                    | leimu::ImageUsages::SAMPLED,
                dimensions: leimu::ImageDim::Dim2,
                extent: leimu::ImageExtent::default()
                    .width(ferris_width)
                    .height(ferris_height),
                memory_type: leimu::MemoryType::DeviceLocal,
                ..Default::default()
            },
            None
        )?;
        let ferris_staging = device.create_buffer(
            leimu::BufferAttributes {
                tag: None,
                size: size_of_val(ferris.as_slice()) as leimu::DeviceSize,
                usage: leimu::BufferUsages::TRANSFER_SRC,
                memory_type: leimu::MemoryType::HostVisiblePreferNonDeviceLocal,
            },
            None
        )?;
        ferris_staging.map(
            leimu::MapMode::WriteOnly,
            duration_secs_f32(0.0),
            |mut map| {
                let mut map = map.write_only_slice(..)?;
                map.copy_from_slice(&ferris);
                Ok(())
            }
        )?;
        let mut staging_cb = command_pool
            .allocate_command_buffer()?;
        let mut recorder = staging_cb.start_recording(duration_secs_f32(0.0))?;
        recorder.copy_buffer_to_image(
            &ferris_staging,
            &ferris_image,
            &[leimu::BufferImageCopy {
                image_extent: leimu::ImageExtent::default()
                    .width(ferris_width)
                    .height(ferris_height),
                image_subresource: leimu::ImageSubresourceLayers {
                    aspects: leimu::ImageAspects::COLOR,
                    ..Default::default()
                },
                ..Default::default()
            }]
        )?;
        recorder.finish();
        device.poll([&mut staging_cb], None)?;
        let descriptor_pool = device.create_descriptor_pool(
            leimu::DescriptorPoolAttributes {
                tag: None,
                max_sets: 1.try_into().unwrap(),
                pool_sizes: leimu::DescriptorPoolSizes {
                    combined_image_sampler: 1.try_into().ok(),
                    ..Default::default()
                },
            },
            None
        )?;
        let sampler = device.create_sampler(leimu::SamplerAttributes {
            flags: leimu::SamplerFlags::ANISOTROPY_ENABLE,
            mag_filter: leimu::SamplerFilter::Linear,
            min_filter: leimu::SamplerFilter::Linear,
            mipmap_mode: leimu::SamplerMipmapMode::Linear,
            wrapping_mode: [leimu::SamplerWrappingMode::Repeat; 3],
            mip_lod_bias: 0.0,
            max_anisotropy: 4.0,
            min_lod: 0.0,
            max_lod: 32.0,
            ..Default::default()
        })?;
        let ferris_view = ferris_image.create_view(
            leimu::ImageViewAttributes::default(),
            None
        )?;
        let ferris_descriptor = descriptor_pool.create_descriptor_set(
            leimu::DescriptorSetAttributes {
                tag: None,
                set: 1,
                bindings: &[leimu::DescriptorBinding {
                    binding: 0,
                    resources: leimu::BindingResources::ImageSampler(&[leimu::ImageSamplerBinding {
                        image_view: &ferris_view,
                        sampler: &sampler,
                    }])
                }]
            },
            &pipeline_layout, 
            None,
            Some(&tmp_alloc.guard()),
        )?.result().unwrap(); 
        let mut current_frame = 0;
        let mut delta_counter = std::time::Instant::now();
        let mut window_size = window.inner_size();
        let mut update_swapchain = true;
        let mut angle = 0.0;
        while event_loop.poll().await {
            match event_loop.event() {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::Resized(new_size) => {
                        window_size = new_size;
                        update_swapchain = true;
                        continue;
                    },
                    WindowEvent::CloseRequested => break,
                    WindowEvent::RedrawRequested => {},
                    _ => continue,
                },
                _ => continue,
            }
            if update_swapchain {
                let new_extent = swapchain.update(&mut leimu::PresentParameters {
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
                create_depth_images(new_extent, &mut depth_images)?;
                update_swapchain = false;
            }
            let delta_time = delta_counter
                .elapsed()
                .as_secs_f32();
            delta_counter = std::time::Instant::now();
            mvp_buffers[current_frame]
                .map(
                    leimu::MapMode::WriteOnly,
                    std::time::Duration::from_secs_f32(1.0),
                    |mut buf| {
                        let mut mapped = buf
                            .write_only::<glam::Mat4>(0)?;
                        let aspect = window_size.width as f32 / window_size.height as f32;
                        let proj_half_x = 3.0 * aspect;
                        let proj_half_y = 3.0;
                        let pos = glam::vec3(0.0, 0.0, 3.0);
                        let model = glam::Mat4::from_scale_rotation_translation(
                            glam::Vec3::new(1.0, 1.0, 1.0),
                            glam::Quat::from_axis_angle(glam::vec3(0.0, 1.0, 0.0), angle),
                            pos,
                        );
                        let view = lh::view::look_at_mat4(
                            glam::vec3(0.0, 1.0, 0.0),
                            pos,
                            glam::vec3(0.0, 1.0, 0.0)
                        );
                        let persp = lh::proj::vulkan::orthographic(
                            -proj_half_x,
                            proj_half_x,
                            -proj_half_y,
                            proj_half_y,
                            0.01,
                            100.0,
                        );
                        mapped.write(
                            persp * view * model
                        );
                        angle = (angle + delta_time) % TAU;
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
            let tmp_alloc = tmp_alloc.guard();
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
                            0.1,
                            0.1,
                            0.1,
                            1.0,
                        ]))
                    )?],
                    depth_stencil_attachment: leimu::DepthStencilAttachment::depth(
                        &depth_images
                            .as_ref()
                            .unwrap()
                            [current_frame],
                        None,
                        leimu::AttachmentLoadOp::Clear,
                        leimu::AttachmentStoreOp::Store,
                        Some(leimu::ClearDepthStencilValue {
                            depth: 1.0,
                            stencil: 0,
                        }),
                    )?,
                    ..Default::default()
                },
                Some(&tmp_alloc),
            )?;
            let pipeline = match graphics_pipelines.entry(swapchain_image.format()) {
                Entry::Vacant(vac) => {
                    let &format = vac.key();
                    vac.insert(create_new_pipeline(format)?)
                },
                Entry::Occupied(occ) => {
                    occ.into_mut()
                },
            };
            pass.bind_vertex_pipeline(pipeline)?;
            pass.pipeline_commands()
                .push_resource_binding(
                    0,
                    0,
                    leimu::BindingResources::Buffer(&[leimu::BufferBinding {
                        buffer: &mvp_buffers[current_frame],
                        offset: 0,
                        range: None,
                    }])
                )?;
            pass.pipeline_commands()
                .bind_descriptor_sets(
                    1,
                    &[&ferris_descriptor]
                )?;
            pass.bind_vertex_buffers(&[leimu::VertexBufferBinding {
                binding: 0,
                buffer: &vertex_buffer,
                offset: 0,
                size: None,
                stride: None,
            }])?;
            pass.bind_index_buffer(&index_buffer, 0, leimu::IndexType::U8)?;
            pass.draw_indexed(
                cube::INDICES.len() as u32,
                1,
                0, 0, 0
            )?;
            pass.finish();
            recorder.finish();
            device.poll([&mut command_buffer], Some(&tmp_alloc))?;
            current_frame = (current_frame + 1) % 3;
        }
        Ok(())
    }) {
        res?
    }
    Ok(())
}
