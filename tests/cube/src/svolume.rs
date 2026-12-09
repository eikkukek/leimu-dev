use std::collections::{HashMap, hash_map::Entry};

use leimu::pipeline_state;

pub struct Svolume {
    device: leimu::Device,
    pipeline_layout: leimu::PipelineLayout,
    pipelines: HashMap<leimu::Format, leimu::MeshPipeline>,
    pub transform_buffers: [leimu::Buffer; 3],
}

impl Svolume {

    pub fn get_pipeline(
        &mut self,
        swapchain_format: leimu::Format,
        depth_stencil_format: leimu::Format,
    ) -> Result<&leimu::MeshPipeline, leimu::AnyError> {
        match self.pipelines.entry(swapchain_format) {
            Entry::Occupied(occ) => {
                Ok(occ.into_mut())
            },
            Entry::Vacant(vac) => {
                Ok(vac.insert(
                    self.device
                        .create_mesh_pipeline(
                            leimu::MeshPipelineAttributes {
                                tag: Some("dust pipeline"),
                                render_formats: leimu::PipelineAttachmentFormats {
                                    view_mask: None,
                                    color: &[swapchain_format],
                                    depth: depth_stencil_format,
                                    stencil: depth_stencil_format,
                                },
                                initial_state: leimu::MeshPipelineState
                                    ::default()
                                    .depth_test_enable(true, false)
                                    .depth_compare_op(leimu::CompareOp::Lt, false)
                                    .depth_write_enable(false, false)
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
                                ..Default::default()
                            },
                            &self.pipeline_layout,
                            None
                        )?,
                ))
            },
        }
    }
}

pub fn setup(device: &leimu::Device) -> Result<Svolume, leimu::AnyError> {
    let pipeline_layout = device.create_pipeline_layout(
        leimu::PipelineLayoutAttributes {
            tag: None,
            ty: leimu::PipelineLayoutType::mesh(
                None,
                device.create_shader_module(
                    leimu::ShaderModuleAttributes {
                        tag: None,
                        spirv: leimu::include_spirv!("../svolume/mesh.spv")
                    },
                    None
                )?.create_stage(leimu::ShaderStageAttributes
                    ::from_entry_point(leimu::EntryPoint::mesh("main"))
                )?,
                None,
            )?,
            set_attributes: &[leimu::DescriptorSetLayoutAttributes {
                set: 0,
                push_descriptor: true,
                ..Default::default()
            }],
            binding_attributes: &[leimu::DescriptorBindingAttributes {
                set: 0,
                binding: 0,
                fill_struct_hole: 1028.try_into().ok(),
                ..Default::default()
            }],
        },
        None
    )?;
    Ok(Svolume {
        device: device.clone(),
        pipeline_layout,
        pipelines: HashMap::default(),
        transform_buffers: super::array_from_fn_result(|_| {
            device.create_buffer(
                leimu::BufferAttributes {
                    tag: None,
                    size: (
                        size_of::<glam::Mat4>() * 3
                        + size_of::<glam::Vec3>()
                    ) as leimu::DeviceSize,
                    usage: leimu::BufferUsages::UNIFORM_BUFFER,
                    memory_type: leimu::MemoryType::HostVisiblePreferDeviceLocal,
                },
                None,
            )
        })?,
    })
}
