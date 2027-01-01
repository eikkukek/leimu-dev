//! Contains all things [`Error`]-related.
//!
//! # New types
//! - [`Error`]: the primary error type returned by `leimu` functions.
//! - [`Description`]: a description of an error.
//!
//! # New traits
//! - [`DescribeResult`]: an extension trait for [`Result`], that provides the [`describe_err`][1]
//!   method.
//!
//! [1]: DescribeResult::describe_err

use core::{
    error,
    fmt::{self, Debug, Display},
};

/// Contains a description of an [`Error`].
///
/// This is just a wrapper around a string, that implements `From<&str>`, `From<FnOnce() -> String`
/// and `From<String>`.
///
/// This allows [`describe_err`][1] to take in many kinds of arguments.
///
/// [1]: DescribeResult::describe_err
pub struct Description {
    description: String,
}

impl Debug for Description {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.description, f)
    }
}

impl Display for Description {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.description, f)
    }
}

impl From<&str> for Description {

    #[inline]
    fn from(value: &str) -> Self {
        Self { description: value.to_string(), }
    }
}

impl<F> From<F> for Description
    where F: FnOnce() -> String
{

    #[inline]
    fn from(value: F) -> Self {
        Self { description: value(), }
    }
}

impl From<String> for Description
{

    #[inline]
    fn from(value: String) -> Self {
        Self { description: value, }
    }
}

pub(super) mod prelude {

    use super::{error, *};

    use crate::*;

    /// A boxed `dyn` [`Error`][error::Error].
    pub type AnyError = Box<dyn error::Error + Send + Sync + 'static>;

    /// The error type returned by most `leimu` functions which may fail.
    #[derive(Debug)]
    pub enum Error {
        /// Contains the description and source of this error.
        Error {
            /// The source of this error.
            source: AnyError,
            /// A description of what went wrong.
            description: Description,
        },
        /// Contains only the description of this error, with no further source.
        String {
            /// A description of what went wrong.
            description: Description,
        },
    }

    impl Error {

        /// Constructs a new error from an optional `source` and a `description`.
        pub fn new<E>(source: Option<E>, description: impl Into<Description>) -> Self
            where E: error::Error + Send + Sync + 'static
        {
            if let Some(source) = source {
                Self::Error { source: Box::new(source), description: description.into(), }
            } else {
                Self::String { description: description.into() }
            }
        }
    }

    impl Display for Error {

        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let disp: &dyn Display = match self {
                Self::Error { description, .. } => description,
                Self::String { description, } => description,
            };
            disp.fmt(f)
        }
    }

    impl error::Error for Error {

        #[inline]
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            match self {
                Self::Error { source, .. } => Some(&**source),
                Self::String { .. } => None,
            }
        }
    }

    macro_rules! impl_into_error {
        ($t:ident, $desc:literal $(,)?) => {
            impl From<$t> for Error {
                #[inline]
                fn from(value: $t) -> Self {
                    Self::new(Some(value), $desc)
                }
            }
        };
    }

    /// An extension trait for [`Result`] that contains a single method [`describe_err`][1].
    ///
    /// `describe_err` takes in any type that implements [`Into<Description>`] and maps the [`Err`] of
    /// the `Result` to [`Error`], which contains the original error and the provided description.
    ///
    /// [1]: Self::describe_err
    pub trait DescribeResult<T> {

        /// Describes the [`Err`] variant of the [`Result`].
        ///
        /// See the [`trait-level`][DescribeResult] documenation for details.
        fn describe_err(self, description: impl Into<Description>) -> Result<T, Error>;
    }

    impl<T, E> DescribeResult<T> for Result<T, E>
        where E: error::Error + Send + Sync + 'static
    {

        fn describe_err(self, description: impl Into<Description>) -> Result<T, Error> {
            self.map_err(|err| Error::Error { source: Box::new(err), description: description.into() })
        }
    }

    /// Indicates an error that's the result of [`Device::query_image_creation_limits`].
    #[derive(Debug)]
    pub enum FormatQueryError {
        /// Indicates that the query was called with invalid input.
        InvalidInput(String),
        /// Indicates the format is not supported on this device.
        FormatNotSupported(Format),
        /// Indicates the specified combination of image usage is not supported on this device.
        UsageNotSupported(ImageUsages, Option<ImageUsages>),
        /// Indicates that an internal error has occurred.
        ///
        /// If this happens, the program **must** be terminated.
        InternalError(Error),
    }

    impl_into_error!(FormatQueryError, "failed to query image creation limits");

    impl Display for FormatQueryError {

        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::InvalidInput(message) => write!(f, "{message}"),
                Self::FormatNotSupported(format) => write!(f, "format `{format}` is not supported on this device for these parameters"),
                Self::UsageNotSupported(usage, stencil) => {
                    if let Some(stencil) = stencil {
                        write!(f, "this combination of usages are not supported here: `usages`: `{usage}`, `stencil_usages`: `{stencil}`")
                    } else {
                        write!(f, "this combination of usages are not supported here: `usages`: `{usage}`")
                    }
                },
                Self::InternalError(_) => write!(f, "an internal error has occurred"),
            }
        }
    }

    impl error::Error for FormatQueryError {

        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            __variant_some!(Self::InternalError = self)
        }
    }

    /// A validation error returned by [`Device::create_shader_module`].
    #[derive(Debug)]
    pub enum ShaderValidationError {
        /// A general validation error.
        ValidationError(String),
        /// Specifies that a SPIR-V capability is not supported in the context.
        CapabilityNotSupported {
            /// The [`spirv::op::Capability`] that didn't pass validation.
            capability: spirv::op::Capability,
            /// The error message.
            message: Option<String>,
        },
        /// Specifies that an error parsing the SPIR-V occurred.
        ParseError(spirv::ParseError),
        /// Specifies that a SPIR-V version is not supported by the device.
        SpirvVersionNotSupported(Version),
        /// Indicates that a Vulkan error occurred.
        VulkanError(VulkanError),
    }
    impl From<spirv_tools::Error> for ShaderValidationError {
        #[inline]
        fn from(value: spirv_tools::Error) -> Self {
            Self::ValidationError(value.to_string())
        }
    }
    impl From<String> for ShaderValidationError {
        #[inline]
        fn from(value: String) -> Self {
            Self::ValidationError(value)
        }
    }
    impl From<spirv::ParseError> for ShaderValidationError {
        #[inline]
        fn from(value: spirv::ParseError) -> Self {
            Self::ParseError(value)
        }
    }
    impl From<VulkanError> for ShaderValidationError {
        #[inline]
        fn from(value: VulkanError) -> Self {
            Self::VulkanError(value)
        }
    }
    impl_into_error!(ShaderValidationError, "shader validation failed");
    impl Display for ShaderValidationError {

        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::ValidationError(message) => {
                    write!(f, "validation of SPIR-V failed because: {message}")
                },
                Self::CapabilityNotSupported { capability, message } => {
                    if let Some(msg) = message {
                        write!(f, "SPIR-V capability {capability:?} not supported because: {msg}")
                    } else {
                        write!(f, "SPIR-V capability {capability:?} not supported")
                    }
                },
                Self::ParseError(_) => {
                    write!(f, "failed to parse SPIR-V")
                },
                Self::SpirvVersionNotSupported(version) => {
                    write!(f, "SPIR-V version `{version}` not supported")
                },
                Self::VulkanError(_) => write!(f, "a Vulkan error occurred"),
            }
        }
    }
    impl error::Error for ShaderValidationError {
        #[inline]
        fn source(&self) -> Option<&(dyn error::Error + 'static)> {
            match self {
                Self::ParseError(err) => Some(err),
                Self::VulkanError(err) => Some(err),
                _ => None,
            }
        }
    }

    /// A reflection error returned by [`ShaderModule::create_stage`].
    #[derive(Debug)]
    pub enum ShaderReflectError {
        /// Indicates that the entry point was not found.
        EntryPointNotFound(EntryPoint<String>),
        /// Indicates a general reflection error.
        ReflectError(spirv::reflect::ReflectError),
        /// Indicates that a descriptor set was not found for a resource.
        NoDescriptorSet(CompactStr),
        /// Indicates that a descriptor binding was not found for a resource.
        NoDescriptorBinding(CompactStr),
        /// Indicates that the shader has more than one push constant.
        TooManyPushConstants,
        /// Indicates that a shader has a different shader stage from what was expected.
        MismatchedShaderStage {
            /// The expected shader stage.
            expected: ExecutionModel,
            /// The shader stage of the shader.
            found: ExecutionModel,
        },
        /// Indicates that the [`Task`] shader stage was used, but the [`vk_ext::task_shader`]
        /// feature is not enabled.
        ///
        /// [`Task`]: ExecutionModel::Task
        TaskShaderNotEnabled,
        /// Indicates that the [`Mesh`] shader stage was used, but the [`vk_ext::mesh_shader`]
        /// feature is not enabled.
        ///
        /// [`Mesh`]: ExecutionModel::Mesh
        MeshShaderNotEnabled,
        /// Indicates that a `spec_id` is duplicated within specialization entries.
        SpecEntryDuplicates {
            /// The duplicate specialization id.
            spec_id: u32,
        },
        /// Indicates that the [`ScalarType`] of a specialization constant is mismatched.
        MismatchedSpecScalarType {
            /// The expected scalar type.
            expected: ScalarType,
            /// The found scalar type.
            found: ScalarType,
        },
        /// Indicates that input variables have overlapping locations.
        InputLocationOverlap {
            /// The duplicate location.
            duplicate_location: u32,
        },
        /// Indicates that reflecting the amount of locations an input variable consumes failed.
        UnknownInputLocationSpan {
            /// The location which reflection failed on.
            location: u32,
        },
    }
    impl_into_error!(ShaderReflectError, "shader reflection failed");
    impl Display for ShaderReflectError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::EntryPointNotFound(entry_point) => {
                    write!(f, "entry point {entry_point:?} not found")
                },
                Self::ReflectError(_) => {
                    write!(f, "reflection error")
                },
                Self::NoDescriptorSet(name) => {
                    write!(f, "descriptor set not found for resource `{name}`")
                },
                Self::NoDescriptorBinding(name) => {
                    write!(f, "descriptor binding not found for resource `{name}`")
                },
                Self::TooManyPushConstants => {
                    write!(f, "more than one push constant range specified for shader")
                },
                Self::MismatchedShaderStage { expected, found } => {
                    write!(f, "mismatched shader stage: expected {expected:?}, found {found:?}")
                },
                Self::TaskShaderNotEnabled => {
                    write!(f, "task shaders are used, but the `vk_ext::task_shader` feature is not enabled")
                },
                Self::MeshShaderNotEnabled => {
                    write!(f, "mesh shaders are used, but the `vk_ext::mesh_shader` feature is not enabled")
                },
                Self::SpecEntryDuplicates { spec_id } => {
                    write!(f, "`spec_id` `{spec_id}` duplicated within `specialization_entries`")
                },
                Self::MismatchedSpecScalarType {
                    expected,
                    found,
                } => {
                    write!(f,
                        "mismatched spec constant scalar type: the expected type is `{:?}`, but the found type is `{:?}`",
                        expected, found,
                    )
                },
                Self::InputLocationOverlap { duplicate_location } => {
                    write!(f, "`Input` variable has a duplicate location `{duplicate_location}`")
                },
                Self::UnknownInputLocationSpan {
                    location,
                } => {
                    write!(f, "unknown `Input` variable location span at `Location` `{location}`")
                }
            }
        }
    }
    impl error::Error for ShaderReflectError {
        #[inline]
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            __variant_some!(Self::ReflectError = self)
        }
    }
    impl From<spirv::reflect::ReflectError> for ShaderReflectError {
        #[inline]
        fn from(value: spirv::reflect::ReflectError) -> Self {
            Self::ReflectError(value)
        }
    }
    impl From<spirv::ParseError> for ShaderReflectError {
        #[inline]
        fn from(value: spirv::ParseError) -> Self {
            Self::ReflectError(value.into())
        }
    }

    /// Indicates that a Vulkan function call returned an error.
    #[derive(Debug)]
    pub struct VulkanError {
        /// The name of the function.
        pub function: &'static str,
        /// The error code.
        pub err: tuhka::vk::Result,
    }
    impl Display for VulkanError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "`{}` failed with error `{}`",
                self.function, self.err,
            )
        }
    }
    impl error::Error for VulkanError {}

    /// An error retuned by [`Device::create_pipeline_layout`]
    #[derive(Debug)]
    pub enum PipelineLayoutError {
        /// Indicates that there is a duplicate descriptor set/binding pair in the layout.
        DuplicateSetBinding {
            /// The duplicate set.
            set: u32,
            /// The duplicate binding.
            binding: u32,
        },
        /// Indicates that inline uniform blocks are used without enabling
        /// [`vk_13::inline_uniform_block`].
        InlineUniformBlockNotEnabled,
        /// Indicates that a descriptor could not be converted to an inline uniform block binding,
        /// because the descriptor type is not [`DescriptorType::UniformBuffer`].
        InvalidInlineUniformBlock {
            /// The name of the resource.
            name: CompactStr,
            /// The reflected type of the resource.
            found_type: DescriptorType,
        },
        /// Indicates that the size of structure would exceed [`u32::MAX`].
        StructSizeTooBig {
            /// The name of the resource.
            resource_name: CompactStr,
            /// The resoulved [`usize`] size of the structure.
            resolved_size: usize,
        },
        /// Indicates that an inline uniform block binding is too large.
        InlineUniformBlockTooBig {
            /// The name of the resource.
            resource_name: CompactStr,
            /// The resolved size of the inline uniform block.
            resolved_size: u32,
            /// The maximum size of a uniform block, as specified by
            /// [`vk_13::inline_uniform_block::Properties::max_size`].
            max_size: u32,
        },
        /// Indicates that the size of an inline uniform block binding couldn't be resolved, because
        /// [`DescriptorBindingAttributes::fill_struct_hole`] was not provided.
        UnresolveInlineUniformBlockSize {
            /// The name of the resource.
            resource_name: CompactStr,
        },
        /// Indicates that the maximum count of descriptors of a type was exceeded in the layout.
        TooManyDescriptors {
            /// The number of resources of `descriptor_types`.
            count: u32,
            /// The maximum allowed number of resources of `descriptor_types`.
            max_count: u32,
            /// The descriptor types counted towards the final count.
            descriptor_types: &'static [DescriptorType],
        },
        /// Indicates that the maximum count of descriptors of a type was exceeded in a shader
        /// stage.
        TooManyDescriptorsInStage {
            /// The [`ExecutionModel`] in which the limit was exceeded.
            stage: ExecutionModel,
            /// The number of resources in `stage` of `descriptor_types`.
            count: u32,
            /// The maximum allowed number of resources in `stage` of `descriptor_types`.
            max_count: u32,
            /// The descriptor types counted towards the final count.
            descriptor_types: &'static [DescriptorType],
        },
        /// Indicates that the maximum total size of all inline uniform blocks in a pipeline layout
        /// was exceeded.
        MaxInlineUniformTotalSizeExceeded {
            /// The maximum allowed total size in bytes.
            max_total_size: u32,
            /// The calculated total size in bytes.
            total_size: u32,
        },
        /// Indicates that there were too many descriptors in `stage`.
        TooManyResourcesInStage {
            /// The calculated count.
            count: u32,
            /// The maximum allowed count.
            max_count: u32,
            /// The [`ExecutionModel`] in which the limit was exceeded.
            stage: ExecutionModel,
        },
        /// Indicates that a push constant range offset is not a multiple of `4`.
        InvalidPushConstantOffset {
            /// The offset.
            offset: u32,
            /// The [`ExecutionModel`] of the invalid push constant.
            stage: ExecutionModel,
        },
        /// Indicates that a push constant range size is not a multiple of `4`.
        InvalidPushConstantSize {
            /// The size.
            size: u32,
            /// The [`ExecutionModel`] of the invalid push constant.
            stage: ExecutionModel,
        },
        /// Indicates that a push constant range would exceed the maximum supported size of the
        /// [`Device`].
        PushConstantTooLarge {
            /// The offset of the push constant range.
            offset: u32,
            /// The size of the push constant range.
            size: u32,
            /// The maximum size, as specified by [`GpuLimits::max_push_constants_size`].
            max_size: u32,
            /// The [`ExecutionModel`] in which the limit was exceeded.
            stage: ExecutionModel,
        },
        /// Indicates that push descriptor sets are used, but the [`vk_14::push_descriptor`] feature
        /// is not enabled.
        PushDescriptorNotEnabled,
        /// Indicates that too many push descriptor sets were included in the layout.
        TooManyPushDescriptors {
            /// The number of push descriptor sets in the layout.
            count: u32,
            /// The maximum allowed push descriptors, as specified in
            /// [`vk_14::push_descriptor::Properties::max_push_descriptors`].
            max_count: u32,
        },
        /// Indicates that a descriptor type that cannot be in a push descriptor set is in a push
        /// descriptor set.
        InvalidPushDescriptorType {
            /// The invalid descriptor type.
            descriptor_type: DescriptorType,
        },
        /// Indicates that variable descriptor count was requested but the
        /// [`vk_12::descriptor_binding_variable_descriptor_count`] feature is not enabled.
        VariableDescriptorCountNotEnabled,
        /// Indicates that both variable descriptor count and push descriptor was requested for a
        /// set.
        VariablePushDescriptorCount,
        /// Indicates that a Vulkan error occurred.
        VulkanError(VulkanError),
    }
    impl_into_error!(PipelineLayoutError, "failed to create pipeline layout");
    impl Display for PipelineLayoutError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::DuplicateSetBinding { set, binding } => {
                    write!(f, "duplicate `set/binding` pair `({set}, {binding})`")
                },
                Self::InlineUniformBlockNotEnabled => {
                    write!(f, "inline uniform blocks used, but the `vk_14::inline_uniform_block` feature is not enbaled")
                },
                Self::InvalidInlineUniformBlock { name, found_type } => {
                    write!(f, "cannot convert descriptor `{found_type:?}` to `InlineUniformBlock` for descriptor binding `{name}`")
                },
                Self::StructSizeTooBig { resource_name, resolved_size } => {
                    write!(f, "the size `{resolved_size}` of the block of resource `{resource_name}` is more than `u32::MAX`")
                },
                Self::InlineUniformBlockTooBig { resource_name, resolved_size, max_size } => {
                    write!(f,
                        "the size `{resolved_size}` of `InlineUniformBlock` binding `{resource_name}` is greater than {}",
                        format_args!("the maximum {max_size}"),
                    )
                },
                Self::UnresolveInlineUniformBlockSize { resource_name } => {
                    write!(f,
                        "the struct size of inline uniform block `{resource_name}` is unresolved"
                    )
                },
                Self::TooManyDescriptors { count, max_count, descriptor_types } => {
                    write!(f, "too many descriptors of type `{descriptor_types:?}` in pipeline layout: {}",
                        format_args!("maximum is `{max_count}`, but count is `{count}`")
                    )
                },
                Self::TooManyDescriptorsInStage { count, max_count, stage, descriptor_types } => {
                    write!(f, "too many descriptors of type `{descriptor_types:?}` in shader stage `{stage:?}: {}",
                        format_args!("maximum is `{max_count}`, but count is `{count}`")
                    )
                },
                Self::MaxInlineUniformTotalSizeExceeded { max_total_size, total_size } => {
                    write!(f,
                        "maximum total size `{max_total_size}` of inline uniform blocks accross all stages exceeded: {}",
                        format_args!("calculated size is `{total_size}`"),
                    )
                },
                Self::TooManyResourcesInStage { count, max_count, stage } => {
                    write!(f,
                        "too many descriptors in shader stage `{stage:?}`: the maximum is `{max_count}`, but the count is `{count}`",
                    )
                },
                Self::InvalidPushConstantOffset { offset, stage } => {
                    write!(f, "the offset of the push constant in stage `{stage:?}` (`{offset}`) is not a multiple of `4`")
                },
                &Self::InvalidPushConstantSize { size, stage } => {
                    if size == 0 {
                        write!(f, "the size of the push constant in stage `{stage:?}` is zero")
                    } else {
                        write!(f, "the size of the push constant in stage `{stage:?}` (`{size}`) is not a multiple of `4`")
                    }
                },
                &Self::PushConstantTooLarge { offset, size, max_size, stage } => {
                    write!(f,
                        "the push constant in stage `{stage:?}` is out of range of the maximum push constant size `{max_size}` {}",
                        format_args!("with offset `{offset}` and size `{size}`")
                    )
                },
                Self::PushDescriptorNotEnabled => {
                    write!(f, "push descriptor used, but the `vk_14::push_descriptor` feature is not enabled")
                },
                Self::TooManyPushDescriptors { count, max_count } => {
                    write!(f, "too many push descriptor declared: the maximum is `{max_count}`, but the count is `{count}`")
                },
                Self::InvalidPushDescriptorType { descriptor_type } => {
                    write!(f, "push descriptor binding has an invalid descriptor type `{descriptor_type:?}`")
                },
                Self::VariableDescriptorCountNotEnabled => {
                    write!(f, "the `vk_12::descriptor_binding_variable_descriptor_count` is not enabled")
                },
                Self::VariablePushDescriptorCount => {
                    write!(f, "both variable descriptor count and push descriptor used in a set")
                },
                Self::VulkanError(_) => write!(f, "a Vulkan error occurred"),
            }
        }
    } 
    impl error::Error for PipelineLayoutError {

        #[inline]
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            __variant_some!(Self::VulkanError = self)
        }
    }
    impl From<VulkanError> for PipelineLayoutError {
        #[inline]
        fn from(value: VulkanError) -> Self {
            Self::VulkanError(value)
        }
    }
    /// An error returned by [`Device::create_vertex_pipeline`] and
    /// [`Device::create_mesh_pipeline`].
    #[derive(Debug)]
    pub enum GraphicsPipelineError {
        /// Indicates that the pipeline layout type is does not match the type of pipeline created.
        MismatchedPipelineLayoutType {
            /// The expected pipeline layout type.
            expected: &'static str,
        },
        /// Indicates an error in validating [pipeline states].
        ///
        /// [pipeline states]: crate::pipeline_state
        StateValidationFailed(DynamicState, Error),
        /// Indicates that [`ShaderSubgroupSizeControl`] is used without enabling
        /// [`vk_13::subgroup_size_control`].
        ShaderSubgroupSizeControlWithoutFeature,
        /// Indicates that [`ShaderSubgroupSizeControl::Required`] is used for a stage that doesn't
        /// allow specifying required subgroup size.
        UnsupportedRequiredSubgroupSize {
            /// The type of shader that isn't supported.
            execution_model: ExecutionModel,
        },
        /// Indicates that the `subgroup_size` of [`ShaderSubgroupSizeControl::Required`], is not in
        /// the range `min_subgroup_size..=max_subgroup_size` of
        /// [`vk_13::subgroup_size_control::Properties`].
        InvalidRequiredRequiredSubgroupSize {
            /// The requested `subgroup_size`.
            required_size: u32,
            /// The minimum supported subgroup size.
            min_size: u32,
            /// The maximum supported subgroup size.
            max_size: u32,
        },
        /// Indicates that a pipeline state cannot be dynamic on the [`Device`].
        DynamicStateNotSupported {
            /// The [`DynamicState`] that is not supported.
            kind: DynamicState,
        },
        /// Indicates that `min_sample_shading` is `Some`, but the [`vk_10::sample_rate_shading`]
        /// feature is not enabled.
        SampleRateShadingNotEnabled,
        /// Indicates that `min_sample_shading` is not in the range `0.0..=1.0`.
        MinSampleShadingNotInRange(f32),
        /// Indicates that the [depth format] doesn't have a depth aspect.
        ///
        /// [depth format]: PipelineAttachmentFormats::depth
        InvalidDepthFormat(Format),
        /// Indicates that the [stencil format] doesn't have a stencil aspect.
        ///
        /// [stencil format]: PipelineAttachmentFormats::depth
        InvalidStencilFormat(Format),
        /// Indicates that a Vulkan error occurred.
        VulkanError(VulkanError),
    }
    impl Display for GraphicsPipelineError {

        #[inline]
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::MismatchedPipelineLayoutType {
                    expected
                } =>
                    write!(f, "`pipeline_layout` is not a {expected} pipeline layout"),
                Self::StateValidationFailed(kind, _) => {
                    write!(f, "failed to validate pipeline state `{kind:?}`")
                },
                Self::ShaderSubgroupSizeControlWithoutFeature => {
                    write!(f, "`ShaderSubgroupSizeControl` used, but the `vk_13::subgroup_size_control` feature is not enabled")
                },
                Self::UnsupportedRequiredSubgroupSize { 
                    execution_model
                } => {
                    write!(f,
                        "`ShaderSubgroupSizeControl::Required` used for `{execution_model:?}` shader, which is not supported"
                    )
                },
                Self::InvalidRequiredRequiredSubgroupSize { required_size, min_size, max_size } => {
                    write!(f,
                        "`subgroup_size` `{required_size}` is not in the range `{min_size}..={max_size}`",
                    )
                },
                Self::DynamicStateNotSupported {
                    kind,
                } => {
                    write!(f, "pipeline state `{kind:?}` can't be dynamic in the `Device`")
                },
                Self::SampleRateShadingNotEnabled => {
                    write!(f,
                        "`min_sample_shading` is `Some`, but the `vk_10::sample_rate_shading` feature is not enabled",
                    )
                },
                Self::MinSampleShadingNotInRange(shading) => {
                    write!(f, "`min_sample_shading` `{shading}` is not in the range `0.0..=1.0")
                },
                Self::InvalidDepthFormat(format) => {
                    write!(f, "`depth` format `{format}` doesn't have a depth component")
                },
                Self::InvalidStencilFormat(format) => {
                    write!(f, "`stencil` format `{format}` doesn't have a depth component")
                },
                Self::VulkanError(_) => {
                    write!(f, "a Vulkan error occurred")
                },
            }
        }
    }
    impl error::Error for GraphicsPipelineError {

        #[inline]
        fn source(&self) -> Option<&(dyn error::Error + 'static)> {
            match self {
                Self::StateValidationFailed(_, err) => Some(err),
                Self::VulkanError(err) => Some(err),
                _ => None,
            }
        }
    }
    impl From<VulkanError> for GraphicsPipelineError {
        #[inline]
        fn from(value: VulkanError) -> Self {
            Self::VulkanError(value)
        }
    }
    /// An error returned by [`Device::create_compute_pipeline`].
    #[derive(Debug)]
    pub enum ComputePipelineError {
        /// Indicates that the pipeline layout type is not a `compute`.
        MismatchedPipelineLayoutType,
        /// Indicates that [`ShaderSubgroupSizeControl`] is used without enabling
        /// [`vk_13::subgroup_size_control`].
        ShaderSubgroupSizeControlWithoutFeature,
        /// Indicates that [`ShaderSubgroupSizeControl::Required`] is used, but is not supported for
        /// the compute stage.
        UnsupportedRequiredSubgroupSize,
        /// Indicates that the `subgroup_size` of [`ShaderSubgroupSizeControl::Required`], is not in
        /// the range `min_subgroup_size..=max_subgroup_size` of
        /// [`vk_13::subgroup_size_control::Properties`].
        InvalidRequiredRequiredSubgroupSize {
            /// The requested `subgroup_size`.
            required_size: u32,
            /// The minimum supported subgroup size.
            min_size: u32,
            /// The maximum supported subgroup size.
            max_size: u32,
        },
        /// Indicates that a Vulkan error occurred.
        VulkanError(VulkanError),
    }
    impl From<VulkanError> for ComputePipelineError {
        #[inline]
        fn from(value: VulkanError) -> Self {
            Self::VulkanError(value)
        }
    }
}

/// Creates an [`Error`] with a formatted message.
#[macro_export]
macro_rules! err {
    ($($t:tt)*) => {
        $crate::Error::new::<$crate::Error>(None, format!($($t)*))
    };
}

pub use prelude::*;
