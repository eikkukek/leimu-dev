use core::ops::Deref;

use bytemuck::{Zeroable, NoUninit, ByteEq, ByteHash};
use tuhka::vk;

use crate::*;

use spirv::op;

/// Specifies the type of a shader descriptor.
///
/// The default value is [`Sampler`][Self::Sampler].
#[repr(i32)]
#[derive(Default, Clone, Copy, Zeroable, ByteEq, ByteHash, Debug)]
pub enum DescriptorType {
    /// Specifies a sampler descriptor.
    /// # SPIR-V type
    /// `OpTypeSampler`.
    #[default]
    Sampler = 0,
    /// Specifies combined image/sampler descriptor
    /// # SPIR-V type
    /// `OpTypeSampledImage`.
    CombinedImageSampler,
    /// Specifies a sampled image descriptor.
    /// # SPIR-V type
    /// `OpTypeImage` with `sampled = 1`.
    SampledImage,
    /// Specifies a storage image descriptor.
    /// # SPIR-V type
    /// `OpTypeImage` with `sampled = 2`.
    StorageImage,
    /// Specifies a uniform texel buffer descriptor 
    /// # SPIR-V type
    /// `OpTypeImage` with `dim = Buffer` and `sampled = 1`.
    UniformTexelBuffer,
    /// Specifies a storage texel buffer descriptor.
    /// # SPIR-V type
    /// `OpTypeImage` with `dim = Buffer` and `sampled = 2`
    StorageTexelBuffer,
    /// Specifies a uniform buffer descriptor.
    /// # SPIR-V type
    /// Block decorated `OpTypeStruct` in a variable of `Uniform` storage class.
    UniformBuffer,
    /// Specifies a storage buffer descriptor.
    /// # SPIR-V type
    /// Block decorated `OpTypeStruct` in a variable of `StorageBuffer` storage class.
    StorageBuffer,
    /// Specifies an input inline uniform block.
    /// # SPIR-V type
    /// Defined identically as [`UniformBuffer`][Self::UniformBuffer]
    InlineUniformBlock,
}
unsafe impl NoUninit for DescriptorType {}
impl DescriptorType {
    /// The number of variants in this enum.
    pub const VARIANT_COUNT: usize = Self::InlineUniformBlock as usize + 1; 
}
impl From<DescriptorType> for vk::DescriptorType {
    #[inline]
    fn from(value: DescriptorType) -> Self {
        static TYPES: [vk::DescriptorType; DescriptorType::VARIANT_COUNT] = [
            vk::DescriptorType::SAMPLER,
            vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
            vk::DescriptorType::SAMPLED_IMAGE,
            vk::DescriptorType::STORAGE_IMAGE,
            vk::DescriptorType::UNIFORM_TEXEL_BUFFER,
            vk::DescriptorType::STORAGE_TEXEL_BUFFER,
            vk::DescriptorType::UNIFORM_BUFFER,
            vk::DescriptorType::STORAGE_BUFFER,
            vk::DescriptorType::INLINE_UNIFORM_BLOCK,
        ];
        TYPES[value as usize]
    }
}
#[repr(u32)]
#[derive(Clone, Copy, Zeroable, ByteEq, ByteHash, Debug)]
pub enum ExecutionModel {
    /// Specifies an entry point in the vertex stage.
    Vertex = 0,
    /// Specifies an entry point in the fragment stage.
    Fragment,
    /// Specifies an entry point in the compute stage.
    Compute,
    /// Specifies an entry point in the task stage.
    TaskEXT,
    /// Specifies an entry point in the mesh stage.
    MeshEXT,
}
unsafe impl NoUninit for ExecutionModel {}
impl ExecutionModel {

    /// The number of variants in this enum.
    pub const VARIANT_COUNT: usize = Self::MeshEXT as usize + 1; 
}
impl From<ExecutionModel> for vk::ShaderStageFlags {
    #[inline]
    fn from(value: ExecutionModel) -> Self {
        static STAGES: [vk::ShaderStageFlags; ExecutionModel::VARIANT_COUNT] = [
            vk::ShaderStageFlags::VERTEX,
            vk::ShaderStageFlags::FRAGMENT,
            vk::ShaderStageFlags::COMPUTE,
            vk::ShaderStageFlags::TASK_EXT,
            vk::ShaderStageFlags::MESH_EXT,
        ];
        STAGES[value as usize]
    }
}
impl From<ExecutionModel> for vk::PipelineStageFlags2 {
    #[inline]
    fn from(value: ExecutionModel) -> Self {
        static STAGES: [vk::PipelineStageFlags2; ExecutionModel::VARIANT_COUNT] = [
            vk::PipelineStageFlags2::VERTEX_SHADER,
            vk::PipelineStageFlags2::FRAGMENT_SHADER,
            vk::PipelineStageFlags2::COMPUTE_SHADER,
            vk::PipelineStageFlags2::TASK_SHADER_EXT,
            vk::PipelineStageFlags2::MESH_SHADER_EXT,
        ];
        STAGES[value as usize]
    }
}
impl From<ExecutionModel> for op::ExecutionModel {
    #[inline]
    fn from(value: ExecutionModel) -> Self {
        static MODELS: [op::ExecutionModel; ExecutionModel::VARIANT_COUNT] = [
            op::ExecutionModel::VERTEX,
            op::ExecutionModel::FRAGMENT,
            op::ExecutionModel::GLCOMPUTE,
            op::ExecutionModel::TASK_EXT,
            op::ExecutionModel::MESH_EXT,
        ];
        MODELS[value as usize]
    }
}
#[derive(Clone, Copy, Debug)]
pub struct EntryPoint<S> {
    pub exec_model: ExecutionModel,
    pub name: S,
}
impl<S> EntryPoint<S> {
    /// Creates an entry point in the [`Vertex`] execution model.
    ///
    /// [`Vertex`]: ExecutionModel::Vertex
    #[inline]
    pub fn vertex(name: S) -> Self {
        Self {
            exec_model: ExecutionModel::Vertex,
            name,
        }
    }
    /// Creates an entry point in the [`Fragment`] execution model.
    ///
    /// [`Fragment`]: ExecutionModel::Fragment
    #[inline]
    pub fn fragment(name: S) -> Self {
        Self {
            exec_model: ExecutionModel::Fragment,
            name,
        }
    }
    /// Creates an entry point in the [`Compute`] execution model.
    ///
    /// [`Compute`]: ExecutionModel::Compute
    #[inline]
    pub fn compute(name: S) -> Self {
        Self {
            exec_model: ExecutionModel::Compute,
            name,
        }
    }
    /// Creates an entry point in the [`TaskEXT`] execution model.
    ///
    /// [`TaskEXT`]: ExecutionModel::TaskEXT
    #[inline]
    pub fn task(name: S) -> Self {
        Self {
            exec_model: ExecutionModel::TaskEXT,
            name,
        }
    }
    /// Creates an entry point in the [`MeshEXT`] execution model.
    ///
    /// [`MeshEXT`]: ExecutionModel::MeshEXT
    #[inline]
    pub fn mesh(name: S) -> Self {
        Self {
            exec_model: ExecutionModel::MeshEXT,
            name,
        }
    }
    #[inline]
    pub fn as_ref(&self) -> EntryPoint<&S> {
        EntryPoint {
            exec_model: self.exec_model,
            name: &self.name
        }
    }
    #[inline]
    pub fn as_deref(&self) -> EntryPoint<&S::Target>
        where S: Deref,
    {
        EntryPoint {
            exec_model: self.exec_model,
            name: self.name.deref(),
        }
    }
    /// Maps the name of the entry point from `S` to `U`.
    #[inline]
    pub fn map_name<T>(self, map: impl FnOnce(S) -> T) -> EntryPoint<T> {
        EntryPoint { exec_model: self.exec_model, name: map(self.name), }
    }
}
bitflags::bitflags! {
    /// A bitmask of supported shader stages.
    #[derive(Clone, Copy, Zeroable, ByteEq, ByteHash, Debug)]
    pub struct ShaderStageFlags: Flags32 {
        /// Specifies that the vertex stage is supported.
        const VERTEX = 0x001;
        /// Specifies that the fragment stage is supported.
        const FRAGMENT = 0x0010;
        /// Specifies that the compute stage is supported.
        const COMPUTE = 0x0020;
        /// Specifies that the task stage is supported.
        const TASK_EXT = 0x0040;
        /// Specifies that the mesh stage is supported.
        const MESH_EXT = 0x0080;
    }
}
unsafe impl NoUninit for ShaderStageFlags {}
impl From<vk::ShaderStageFlags> for ShaderStageFlags {
    #[inline]
    fn from(value: vk::ShaderStageFlags) -> Self {
        Self::from_bits_retain(value.as_raw())
    }
}
impl From<ShaderStageFlags> for vk::ShaderStageFlags {
    #[inline]
    fn from(value: ShaderStageFlags) -> Self {
        Self::from_raw(value.bits())
    }
}
