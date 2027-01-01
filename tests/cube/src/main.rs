mod cube;
mod mesh;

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
    iter::IteratorExt,
};

use cwinit::{run_app, Event, winit::{self, event::WindowEvent}};

use winit::window;

use glam::camera::lh;

fn duration_secs_f32(secs: f32) -> std::time::Duration {
    std::time::Duration::from_secs_f32(secs)
}

fn array_from_fn_result<T, const N: usize, E>(
    f: impl FnMut(usize) -> Result<T, E>
) -> Result<[T; N], E>
{
    let res: [_; N] = array::from_fn(f);
    let mut uninit: [_; N] = array::from_fn(|_| core::mem::MaybeUninit::uninit());
    for (i, res) in res.into_iter().enumerate() {
        match res {
            Ok(val) => { uninit[i].write(val); },
            Err(err) => {
                for v in &mut uninit[0..i] {
                    unsafe {
                        v.assume_init_drop();
                    }
                }
                Err(err)?
            },
        }
    }
    Ok(array::from_fn(|i| unsafe { uninit[i].assume_init_read() }))
}

fn create_ferris_image(
    device: &leimu::Device,
    command_pool: &leimu::CommandPool,
) -> Result<leimu::ImageView, leimu::AnyError> {
    let mut ferris = image::load(
        Cursor::new(include_bytes!("../ferris.png")),
        image::ImageFormat::Png,
    )?;
    ferris.set_color_space(image::metadata::Cicp::SRGB)?;
    let ferris_width = ferris.width();
    let ferris_height = ferris.height();
    let ferris = ferris.to_rgba8().into_raw();
    let limits = device.query_image_creation_limits(
        leimu::Format::R8g8b8a8_Srgb,
        leimu::ImageDim::Dim2,
        leimu::ImageUsages::TRANSFER_DST
        | leimu::ImageUsages::SAMPLED
        | leimu::ImageUsages::COLOR_ATTACHMENT,
        None,
        Default::default(),
        &[]
    )?;
    let mip_levels = limits.max_mip_levels
        .min(
            ferris_width.max(
                ferris_height
            ).bit_width()
        );
    let ferris_image = device.create_image(
        leimu::ImageAttributes {
            format: leimu::Format::R8g8b8a8_Srgb,
            dimensions: leimu::ImageDim::Dim2,
            usage: leimu::ImageUsages::TRANSFER_DST
                | leimu::ImageUsages::SAMPLED
                | leimu::ImageUsages::COLOR_ATTACHMENT,
            extent: leimu::ImageExtent::default()
                .width(ferris_width)
                .height(ferris_height),
            memory_type: leimu::MemoryType::DeviceLocal,
            mip_levels,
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
            ..Default::default()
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
    let mut staging = command_pool
        .allocate_command_buffer()?;
    let mut recorder = staging.record(duration_secs_f32(0.0))?;
    recorder.copy_buffer_to_image(
        leimu::BufferTexelCopy {
            buffer: &ferris_staging,
            region: Default::default(),
        },
        leimu::ImageTexelCopy {
            image: &ferris_image,
            subresource: leimu::ImageSubresourceLayers {
                aspects: leimu::ImageAspects::COLOR,
                ..Default::default()
            },
            offset: Default::default(),
        },
        leimu::ImageExtent::default()
                .width(ferris_width)
                .height(ferris_height)
    )?;
    recorder.finish();
    let pipeline_layout = device.create_pipeline_layout(
        leimu::PipelineLayoutAttributes {
            tag: None,
            ty: leimu::PipelineLayoutType::vertex(
                &device.create_shader_module(
                    leimu::ShaderModuleAttributes {
                        tag: None,
                        spirv: include_spirv!("glsl/blit/vert.spv"),
                    },
                    None
                )?.create_stage(leimu::ShaderStageAttributes::from_entry_point(
                    leimu::EntryPoint::vertex("main"),
                ))?,
                &device.create_shader_module(
                    leimu::ShaderModuleAttributes {
                        tag: None,
                        spirv: include_spirv!("glsl/blit/frag.spv"),
                    },
                    None
                )?.create_stage(leimu::ShaderStageAttributes::from_entry_point(
                    leimu::EntryPoint::fragment("main"),
                ))?,
            )?,
            set_attributes: &[leimu::DescriptorSetLayoutAttributes {
                set: 0,
                flags: leimu::DescriptorSetLayoutFlags::PUSH_DESCRIPTOR,
                ..Default::default()
            }],
            binding_attributes: &[],
        },
        None
    )?;
    let pipeline = device.create_vertex_pipeline(
        leimu::VertexPipelineAttributes {
            render_formats: leimu::PipelineAttachmentFormats {
                color: &[leimu::Format::R8g8b8a8_Srgb],
                ..Default::default()
            },
            initial_state: leimu::VertexPipelineState::default()
                .color_blend_enable(
                    &[false],
                    false
                ).color_blend_equation(
                    &[Default::default()],
                    false
                ).color_write_mask(
                    &[Default::default()],
                    false
                ),
            ..Default::default()
        },
        &pipeline_layout,
        None,
        None,
    )?;
    let mut blit_cbs
        = Vec::with_capacity(mip_levels as usize - 1);
    (0..mip_levels - 1)
        .map(|_| {
            command_pool.allocate_command_buffer()
        }).try_for_each(
            |_| {
                blit_cbs.push(command_pool.allocate_command_buffer()?);
                Result::<_, leimu::AnyError>::Ok(())
            }
        )?;
    let sampler = device.create_sampler(
        leimu::attributes::SamplerAttributes {
            min_filter: leimu::SamplerFilter::Linear,
            mag_filter: leimu::SamplerFilter::Linear,
            ..Default::default()
        }
    )?;
    let mut previous_view = ferris_image
        .create_view(
            leimu::ImageViewAttributes {
                range: leimu::ImageSubresourceRange {
                    aspects: leimu::ImageAspects::COLOR,
                    base_mip_level: 0,
                    level_count: 1.try_into().ok(),
                    ..Default::default()
                },
                ..Default::default()
            },
            None
        )?;
    for (mut level, cb) in blit_cbs
        .iter_mut()
        .enumerate_u32()
    {
        level += 1;
        let view = ferris_image
            .create_view(
                leimu::ImageViewAttributes {
                    range: leimu::ImageSubresourceRange {
                        aspects: leimu::ImageAspects::COLOR,
                        base_mip_level: level,
                        level_count: 1.try_into().ok(),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                None
            )?;
        let mut recorder = cb.record(duration_secs_f32(0.0))?;
        let extent = ferris_image
            .extent()
            .lod(level);
        let mut pass = recorder.render_pass(
            leimu::RenderPassAttributes {
                tag: None,
                render_area: leimu::RenderArea::from_extent(extent),
                layers: Default::default(),
                color_attachments: &[leimu::ColorAttachment::new(
                    &view,
                    None,
                    leimu::AttachmentLoadOp::Clear,
                    leimu::AttachmentStoreOp::Store,
                    leimu::ClearColorValue::F32(Default::default()),
                )?],
                depth_stencil_attachment: Default::default(),
            },
            None,
        )?;
        pass.bind_vertex_pipeline(&pipeline)?;
        pass.pipeline_commands()
            .push_descriptor_binding(
                0, 0,
                leimu::BindingResources::ImageSampler(&[leimu::ImageSamplerBinding {
                    image_view: &previous_view,
                    sampler: &sampler,
                }])
            )?;
        pass.bind_vertex_buffers(&[])?;
        pass.draw(6, 1, 0, 0)?;
        pass.finish();
        previous_view = view;
    }
    device.poll([&mut staging]
        .into_iter()
        .chain(blit_cbs.iter_mut())
    )?;
    Ok(ferris_image.create_view(
        leimu::attributes::ImageViewAttributes {
            range: leimu::ImageSubresourceRange {
                aspects: leimu::ImageAspects::COLOR,
                ..Default::default()
            },
            ..Default::default()
        },
        None,
    )?)
}

fn main() -> Result<(), leimu::AnyError> {
    env_logger::init();
    if let Some(res) = run_app::<_, leimu::AnyError>(async move |mut event_loop| {
        let tmp_alloc = Arena
            ::with_fallback(1 << 16)
            .unwrap();
        let instance = leimu::Instance
            ::new_in_display(
                "cube",
                leimu::Version::default(),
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
                    leimu::vk_10::sampler_anisotropy::require(),
                    leimu::vk_12::descriptor_binding_variable_descriptor_count::require(),
                    leimu::vk_14::push_descriptor::require(),
                    leimu::vk_khr::swapchain::require(),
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
        let vertex_stage = device.create_shader_module(
            leimu::ShaderModuleAttributes {
                tag: None,
                spirv: include_spirv!("glsl/object/vert.spv"),
            },
            None
        )?.create_stage(leimu::ShaderStageAttributes
            ::from_entry_point(leimu::EntryPoint::vertex("main")))?;
        let cube_mesh = mesh::Mesh::new(
            &device,
            &cube::VERTICES,
            &cube::INDICES
        )?;
        let pipeline_layout = device.create_pipeline_layout(
            leimu::PipelineLayoutAttributes {
                tag: Some("graphics layout"),
                ty: leimu::PipelineLayoutType::vertex(
                    &vertex_stage,
                    Some(&device.create_shader_module(
                        leimu::ShaderModuleAttributes {
                            tag: None,
                            spirv: include_spirv!("glsl/object/frag.spv")
                        },
                        None
                    )?.create_stage(leimu::ShaderStageAttributes
                        ::from_entry_point(leimu::EntryPoint::fragment("main")))?,
                    )
                )?,
                set_attributes: &[],
                binding_attributes: &[],
            },
            None
        )?;
        let depth_format = [
            leimu::Format::D32_Sfloat,
            leimu::Format::D16_Unorm,
        ].into_iter().find(|&format| {
            device.query_format_features_image(format)
                .contains(
                    leimu::FormatFeatures::DEPTH_STENCIL_ATTACHMENT
                    | leimu::FormatFeatures::SAMPLED_IMAGE
                )
        }).ok_or_else(||
            leimu::err!("no suitable depth/stencil format found")
        )?;
        let create_new_pipeline = |
            format: leimu::Format
        | -> Result<leimu::VertexPipeline, leimu::GraphicsPipelineError>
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
                        .color_blend_equation(
                            &[leimu::ColorBlendEquation {
                                src_color_blend_factor: leimu::BlendFactor::SrcAlpha,
                                dst_color_blend_factor: leimu::BlendFactor::OneMinusSrcAlpha,
                                color_blend_op: leimu::BlendOp::Add,
                                src_alpha_blend_factor: leimu::BlendFactor::One,
                                dst_alpha_blend_factor: leimu::BlendFactor::OneMinusSrcAlpha,
                                alpha_blend_op: leimu::BlendOp::Add,
                            }],
                            false
                        ).color_blend_enable(
                            &[true],
                            false
                        ).color_write_mask(
                            &[leimu::ColorComponents::RGBA],
                            false
                        ).vertex_input(
                            pipeline_state::VertexInput {
                                bindings: leimu::sorted![leimu::VertexInputBindingDescription {
                                    stride: size_of::<mesh::Vertex>() as u32,
                                    ..Default::default()
                                }],
                                attributes: leimu::sorted![
                                    leimu::VertexInputAttributeDescription {
                                        location: 0,
                                        format: leimu::Format::R32g32b32_Sfloat,
                                        offset: offset_of!(mesh::Vertex, pos) as u32,
                                        ..Default::default()
                                    },
                                    leimu::VertexInputAttributeDescription {
                                        location: 1,
                                        format: leimu::Format::R32g32_Sfloat,
                                        offset: offset_of!(mesh::Vertex, uv) as u32,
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
                None,
                None,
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
            let images: [_; 3] = array_from_fn_result(|_|
                device.create_image(
                    leimu::ImageAttributes {
                        format: depth_format,
                        usage: leimu::ImageUsages::DEPTH_STENCIL_ATTACHMENT,
                        extent,
                        ..Default::default()
                    },
                    None
                )
            )?;
            let views: [_; 3] = array_from_fn_result(|i| {
                images[i].create_view(
                    Default::default(),
                    None
                )
            })?;
            *depth_images = Some(views);
            Ok(())
        };
        let mut graphics_pipelines = HashMap::new();
        let present_queue = device.get_queue("present queue").unwrap();
        let swapchain = device.create_swapchain(
            Some("swapchain"),
            surface,
            present_queue,
        )?;
        let command_pool = present_queue.create_command_pool(
            leimu::CommandPoolAttributes {
                tag: Some("main command pool"),
                ..Default::default()
            },
        )?;
        let mut command_buffer = command_pool
            .allocate_command_buffer()?
            .with_tag("render pass command buffer"); 
        let descriptor_pool = device.create_descriptor_pool(
            leimu::DescriptorPoolAttributes {
                tag: None,
                max_sets: 1.try_into().unwrap(),
                pool_sizes: leimu::DescriptorPoolSizes {
                    combined_image_sampler: 1.try_into().ok(),
                    ..Default::default()
                },
                ..Default::default()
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
        let ferris_view = create_ferris_image(&device, &command_pool)?;
        let ferris_descriptor = descriptor_pool.create_descriptor_set(
            leimu::DescriptorSetAttributes {
                tag: None,
                set: 0,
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
        )?.result().unwrap(); 
        let mut current_frame = 0;
        let mut delta_counter = std::time::Instant::now();
        let mut window_size = window.inner_size();
        let mut update_swapchain = true;
        let mut cube_angle = 0.0;
        let cube_pos = glam::vec3(0.0, 0.0, 3.0);
        let camera_view = lh::view::look_at_mat4(
            glam::vec3(0.0, 1.0, 0.0),
            cube_pos,
            glam::vec3(0.0, 1.0, 0.0)
        );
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
            let cube_model = glam::Mat4::from_scale_rotation_translation(
                glam::Vec3::new(1.0, 1.0, 1.0),
                glam::Quat::from_axis_angle(glam::vec3(0.0, 1.0, 0.0), cube_angle),
                cube_pos,
            );
            cube_angle = (cube_angle + delta_time) % TAU;
            window.request_redraw();
            let swapchain_image = match swapchain.acquire_next_image(
                std::time::Duration::from_secs_f32(1.0),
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
            let mut recorder = command_buffer.record(
                leimu::duration_from_secs(1.0),
            )?;
            let extent = swapchain_image.extent();
            let camera_proj = {
                let aspect = window_size.width as f32 / window_size.height as f32;
                let proj_half_x = 3.0 * aspect;
                let proj_half_y = 3.0;
                lh::proj::vulkan::orthographic(
                    -proj_half_x,
                    proj_half_x,
                    -proj_half_y,
                    proj_half_y,
                    0.01,
                    100.0,
                )
            };
            let camera_proj_view = camera_proj * camera_view;
            let tmp_alloc = tmp_alloc.guard();
            let mut pass = recorder.render_pass(
                leimu::RenderPassAttributes {
                    tag: Some("scene pass"),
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
                    depth_stencil_attachment: leimu::DepthStencilAttachment
                    ::depth(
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
                .bind_descriptor_sets(
                    0,
                    &[&ferris_descriptor]
                )?;
            pass.pipeline_commands()
                .push_constants(
                    0,
                    bytemuck::bytes_of(&[camera_proj_view, cube_model]),
                )?;
            pass.bind_vertex_buffers(&[leimu::VertexBufferBinding {
                binding: 0,
                buffer: &cube_mesh.vertex_buffer,
                offset: 0,
                size: None,
                stride: None,
            }])?;
            pass.bind_index_buffer(&cube_mesh.index_buffer, 0, leimu::IndexType::U32)?;
            pass.draw_indexed(
                cube::INDICES.len() as u32,
                1,
                0, 0, 0
            )?;
            pass.finish();
            recorder.finish();
            device.poll([&mut command_buffer])?;
            current_frame = (current_frame + 1) % 3;
        }
        Ok(())
    }) {
        res?
    }
    Ok(())
}
