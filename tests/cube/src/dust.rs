use std::collections::{HashMap, hash_map::Entry};

use leimu::pipeline_state;

pub struct Dust {
    device: leimu::Device,
    pipeline_layout: leimu::PipelineLayout,
    pipelines: HashMap<leimu::Format, leimu::MeshPipeline>,
}

impl Dust {

    pub fn get_pipeline(
        &mut self,
        swapchain_format: leimu::Format,
        depth_format: leimu::Format,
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
                                    depth: depth_format,
                                    stencil: leimu::Format::Undefined,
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

pub fn setup(device: &leimu::Device) -> Result<Dust, leimu::AnyError> {
    let pipeline_layout = device.create_pipeline_layout(
        leimu::PipelineLayoutAttributes {
            tag: None,
            ty: leimu::PipelineLayoutType::mesh(
                None,
                device.create_shader_module(
                    leimu::ShaderModuleAttributes {
                        tag: None,
                        spirv: leimu::include_spirv!("../dust/mesh.spv")
                    },
                    None
                )?.create_stage(leimu::ShaderStageAttributes
                    ::from_entry_point(leimu::EntryPoint::mesh("main"))
                )?,
                Some(device.create_shader_module(
                    leimu::ShaderModuleAttributes {
                        tag: None,
                        spirv: leimu::include_spirv!("../dust/frag.spv")
                    },
                    None
                )?.create_stage(leimu::ShaderStageAttributes
                    ::from_entry_point(leimu::EntryPoint::fragment("main"))
                )?)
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
    Ok(Dust {
        device: device.clone(),
        pipeline_layout,
        pipelines: HashMap::default(),
    })
}
