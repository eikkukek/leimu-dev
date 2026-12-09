use core::ops::Deref;

use bytemuck::{Zeroable, NoUninit, ByteEq, ByteHash};
use tuhka::vk;

use crate::*;

use spirv::op;

/// Specifies the execution model of a shader.
///
/// A shader [`EntryPoint`] comprises of this and the name of the entry point.
#[repr(u32)]
#[derive(Clone, Copy, Zeroable, ByteEq, ByteHash, Debug)]
pub enum ExecutionModel {
    /// Specifies the vertex execution model.
    Vertex = 0,
    /// Specifies the fragment execution model.
    Fragment,
    /// Specifies the compute execution model.
    Compute,
    /// Specifies the task execution model.
    Task,
    /// Specifies the mesh execution model.
    Mesh,
}
unsafe impl NoUninit for ExecutionModel {}
impl ExecutionModel {

    /// The number of variants in this enum.
    pub const VARIANT_COUNT: usize = Self::Mesh as usize + 1; 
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
impl From<ExecutionModel> for ShaderStageFlags {
    #[inline]
    fn from(value: ExecutionModel) -> Self {
        static STAGES: [ShaderStageFlags; ExecutionModel::VARIANT_COUNT] = [
            ShaderStageFlags::VERTEX,
            ShaderStageFlags::FRAGMENT,
            ShaderStageFlags::COMPUTE,
            ShaderStageFlags::TASK,
            ShaderStageFlags::MESH,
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
/// An entry point in a SPIR-V module comprising of an [`ExecutionModel`] and a name.
///
/// "Execution model" is the same as "shader stage" in many other graphics APIs including Vulkan.
/// This name is chosen because it maps directly to the SPIR-V naming convention and disambiguates
/// it from [`ShaderStage`], which represents reflected shader in an entry point.
#[derive(Clone, Copy, Debug)]
pub struct EntryPoint<S> {
    /// The execution model/stage of the entry point.
    pub execution_model: ExecutionModel,
    /// The UTF-8 name of the entry point.
    pub name: S,
}
impl<S> EntryPoint<S> {
    /// Creates an entry point in the [`Vertex`] execution model.
    ///
    /// [`Vertex`]: ExecutionModel::Vertex
    #[inline]
    pub fn vertex(name: S) -> Self {
        Self {
            execution_model: ExecutionModel::Vertex,
            name,
        }
    }
    /// Creates an entry point in the [`Fragment`] execution model.
    ///
    /// [`Fragment`]: ExecutionModel::Fragment
    #[inline]
    pub fn fragment(name: S) -> Self {
        Self {
            execution_model: ExecutionModel::Fragment,
            name,
        }
    }
    /// Creates an entry point in the [`Compute`] execution model.
    ///
    /// [`Compute`]: ExecutionModel::Compute
    #[inline]
    pub fn compute(name: S) -> Self {
        Self {
            execution_model: ExecutionModel::Compute,
            name,
        }
    }
    /// Creates an entry point in the [`Task`] execution model.
    ///
    /// [`Task`]: ExecutionModel::Task
    #[inline]
    pub fn task(name: S) -> Self {
        Self {
            execution_model: ExecutionModel::Task,
            name,
        }
    }
    /// Creates an entry point in the [`Mesh`] execution model.
    ///
    /// [`Mesh`]: ExecutionModel::Mesh
    #[inline]
    pub fn mesh(name: S) -> Self {
        Self {
            execution_model: ExecutionModel::Mesh,
            name,
        }
    }
    /// Converts `&EntryPoint<S>` to `EntryPoint<&S>`.
    #[inline]
    pub fn as_ref(&self) -> EntryPoint<&S> {
        EntryPoint {
            execution_model: self.execution_model,
            name: &self.name
        }
    }
    /// Converts `&EntryPoint<S>` to `EntryPoint<&S::Target>`, where `S` implements [`Deref`].
    #[inline]
    pub fn as_deref(&self) -> EntryPoint<&S::Target>
        where S: Deref,
    {
        EntryPoint {
            execution_model: self.execution_model,
            name: self.name.deref(),
        }
    }
    /// Maps the name of the entry point from `S` to `U`.
    #[inline]
    pub fn map_name<T>(self, map: impl FnOnce(S) -> T) -> EntryPoint<T> {
        EntryPoint { execution_model: self.execution_model, name: map(self.name), }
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
        const TASK = 0x0040;
        /// Specifies that the mesh stage is supported.
        const MESH = 0x0080;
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
