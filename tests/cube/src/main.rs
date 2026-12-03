use core::error;

use cwinit::{run_app, Event, winit};
use winit::{window, event::WindowEvent};

fn main() -> Result<(), leimu::AnyError>{
    if let Some(res) = run_app::<_, leimu::AnyError>(async |mut event_loop| {
        let instance = leimu::Instance
            ::new_in_display(&*event_loop)?;
        let suitable_gpus = instance
            .find_suitable_gpus(leimu::DeviceAttributes {
                required_features: [
                    leimu::vk_khr::swapchain::require(),
                ].into_iter().collect(),
            })?;
        let window = event_loop.create_window(
            window::WindowAttributes::default()
                .with_title("cube")
                .with_inner_size(winit::dpi::PhysicalSize::new(512, 512))
        )?;
        let surface = instance.create_surface(
            Some("surface"),
            &window,
        )?;
        let gpu = suitable_gpus
            .gpus()
            .find(|gpu| gpu.gpu_type == leimu::GpuType::Discrete)
            .unwrap_or(suitable_gpus.get_gpu(0));
        let graphics_queue_family = gpu.queue_families
            .iter()
            .find(|q| q.flags.contains(leimu::QueueFlags::GRAPHICS))
            .unwrap();
        let graphics_queue_attributes = leimu::DeviceQueueAttributes {
            queue_family_index: graphics_queue_family.index,
            queue_priorities: &[1.0],
            queue_tags: &["graphics queue"],
        };
        let present_queue_family = suitable_gpus.get_gpu_present_support(
            gpu.index,
            &surface
        ).next().unwrap();
        let (present_queue_attributes, alias) = if graphics_queue_family
            .index == present_queue_family.index
        {
            (None, Some("present queue"))
        } else {
            (Some(leimu::DeviceQueueAttributes {
                queue_family_index: present_queue_family.index,
                queue_priorities: &[1.0],
                queue_tags: &["present queue"],
            }), None)
        };
        let device = suitable_gpus.create_device(
            gpu.index,
            [graphics_queue_attributes]
                .into_iter()
                .chain(present_queue_attributes),
            [].into_iter().chain(alias
                .into_iter()
                .map(|alias| ("graphics queue", alias))
            ),
        )?;
        let graphics_queue = device
            .get_queue("graphics queue")
            .unwrap();
        let present_queue = device
            .get_queue("present queue")
            .unwrap();
        let swapchain = device.create_swapchain(
            Some("swapchain"),
            surface,
            present_queue.clone(),
        )?;
        let command_pool = device.create_command_pool(
            Some("command pool"),
            graphics_queue.clone(),
        )?;
        let timeout = std::time::Duration::from_secs_f32(1.0);
        let mut command_buffer = command_pool.allocate_command_buffer()?;
        let tmp_alloc = leimu::mem::arena::Arena::with_fallback(1 << 16).unwrap();
        while event_loop.poll().await {
            match event_loop.event() {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => break,
                    WindowEvent::Resized(new_size) => {
                        swapchain.update(&mut leimu::PresentParameters {
                            window_width: new_size.width,
                            window_height: new_size.height,
                            desired_image_count: 3,
                            clip: false,
                            select_surface_format: &mut |formats| {
                                for (i, format) in formats.iter().enumerate() {
                                    if format.format == leimu::Format::B8g8r8a8_Srgb
                                        && format.color_space == leimu::ColorSpace::SRGB_NONLINEAR_KHR
                                    {
                                        return i
                                    }
                                }
                                0
                            },
                            select_composite_alpha: &mut |_| leimu::CompositeAlphaBit::Opaque,
                        })?;
                        continue;
                    },
                    WindowEvent::RedrawRequested => {},
                    _ => continue,
                },
                _ =>  continue,
            }
            let view = match swapchain
                .acquire_next_image(timeout, Some(&tmp_alloc))?
            {
                leimu::AcquireImageResult::Ok(view) => view,
                leimu::AcquireImageResult::Suboptimal(view) => view,
                _ => continue,
            };
            let extent = view.extent();
            let mut recorder = command_buffer
                .start_recording(timeout)?;
            let pass = recorder.render_pass(
                leimu::RenderPassAttributes {
                    tag: None,
                    render_area: leimu::RenderArea {
                        width: extent.width,
                        height: extent.height,
                        ..Default::default()
                    },
                    layers: Default::default(),
                    color_attachments: &[leimu::ColorAttachment::new(
                        &view,
                        None, 
                        leimu::AttachmentLoadOp::Clear,
                        leimu::AttachmentStoreOp::Store,
                        Some(leimu::ClearColorValue::F32([1.0, 0.0, 0.0, 1.0])),
                    )?],
                    depth_stencil_attachment: Default::default(),
                },
                Some(&tmp_alloc),
            )?;
            pass.finish();
            recorder.finish();
            device.poll([&mut command_buffer], Some(&tmp_alloc))?;
            window.request_redraw();
        }
        Ok(())
    }) {
        res?
    }
    Ok(())
}
