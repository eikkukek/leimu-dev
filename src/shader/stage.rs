use core::{
    ffi::CStr,
    ops::Range,
};
use tuhka::vk;

use crate::*;

use sync::Arc;
use spirv::{op, reflect::{self, ResourceType}, WordExt};
use mem::{vec32, alloc_vec::Vec32};
use bitflags::bitflags;

/// Specifies the number of shader resources in a binding.
///
/// The count may be a [statically known count][1] or a [count that's resolved at runtime][2].
///
/// [1]: Self::Static
/// [2]: Self::Runtime
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShaderResourceCount {
    /// A statically known count.
    Static(u32),
    /// A count that's resolved at runtime.
    Runtime {
        /// The "declared" count of the resource.
        ///
        /// This is the count that would result if the runtime array had a length of `1`.
        declared: u32
    },
}
impl From<reflect::ResourceCount> for ShaderResourceCount {
    #[inline]
    fn from(value: reflect::ResourceCount) -> Self {
        match value {
            reflect::ResourceCount::Static(count) => {
                Self::Static(count as u32)
            },
            reflect::ResourceCount::Runtime { declared } => {
                Self::Runtime { declared: declared as u32 }
            },
        }
    }
}

bitflags! {

    /// Specifies usage of image resources in a shader.
    #[repr(transparent)]
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct ShaderImageAttributes: u32 {
        /// Specifies that the shader images are storage images, which are used for atomic
        /// operations.
        const STORAGE_ATOMIC = 0x1;
        /// Specifies that the shader images are storage images, which are read from without
        /// specifying the format in the shader.
        const READ_WITHOUT_FORMAT = 0x2;
        /// Specifies that the shader images are storage images, which are written to without
        /// specifying the format in the shader.
        const WRITE_WITHOUT_FORMAT = 0x4;
    }
}

/// A shader resource.
#[derive(Clone)]
pub struct ShaderResource {
    /// The execution model of the entry point this resource is contained in.
    pub execution_model: ExecutionModel,
    /// The name of this resource.
    pub name: CompactStr,
    /* not supported for now
    /// The value of an optional input attachment index.
    pub input_attachment_index: Option<u32>,
    */
    /// The `DescriptorSet` of this resource.
    pub set: u32,
    /// The `Binding` of this resource.
    pub binding: u32,
    /// The [`DescriptorType`] of this resource.
    pub ty: DescriptorType,
    /// The number of these resources.
    ///
    /// This could be either static or defined during runtime.
    pub count: ShaderResourceCount,
    /// The size of the struct if this resource is a block.
    pub struct_size: Option<reflect::TypeSizeHint>,
    /// Information about the usage of image resources in the shader, if this resource is an
    /// image resource.
    pub image_attributes: ShaderImageAttributes,
    /// The format of the image, if this resource is an image.
    ///
    /// This is [`Format::Undefined`] if the format is not specified or if this resource is not an
    /// image.
    pub image_format: Format,
}

/// A shader push constant range.
#[derive(Clone, Copy)]
pub struct PushConstantRange {
    /// The execution model of the entry point this resource is contained in.
    pub execution_model: ExecutionModel,
    /// The offset of this range.
    pub offset: u32,
    /// The size of this range.
    pub size: u32,
}
impl From<PushConstantRange> for vk::PushConstantRange {    
    #[inline]
    fn from(value: PushConstantRange) -> Self {
        Self {
            stage_flags: value.execution_model.into(),
            offset: value.offset,
            size: value.size,
        }
    }
}
static_assertions::const_assert!(!::core::mem::needs_drop::<PushConstantRange>());

/// Specifies an input or output variable with the `Location` decoration in SPIR-V.
#[derive(Clone, Copy)]
pub struct UserDefinedVariable {
    /// The `Location` decoration value.
    pub location: u32,
    /// How many consecutive locations this variable consumes starting from [`location`].
    ///
    /// [`location`]: Self::location
    pub location_span: u32,
}
static_assertions::const_assert!(!::core::mem::needs_drop::<UserDefinedVariable>());
impl IntoIterator for UserDefinedVariable {

    type Item = u32;
    type IntoIter = Range<u32>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.location..self.location + self.location_span
    }
}

/// Represents the `LocalSize` or resolved `LocalSizeId` execution mode in a shader.
#[derive(Clone, Copy)]
pub struct LocalSize {
    /// The `x` dimension of the local size.
    pub x: u32,
    /// The `y` dimension of the local size.
    pub y: u32,
    /// The `z` dimension of the local size.
    pub z: u32,
}

/// Specifies the value of a specialization constant.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SpecializationValue {
    /// A boolean value.
    Bool(bool),
    /// 16-bit floating point value.
    ///
    /// This is represented as a [`u16`] bit pattern since `f16` is not stable.
    F16(u16),
    /// 32-bit floating point value.
    F32(f32),
    /// 64-bit floating point value.
    F64(f64),
    /// 8-bit signed integer value.
    I8(i8),
    /// 16-bit signed integer value.
    I16(i16),
    /// 32-bit signed integer value.
    I32(i32),
    /// 64-bit signed integer value.
    I64(i64),
    /// 8-bit unsigned integer value.
    U8(u8),
    /// 16-bit unsigned integer value.
    U16(u16),
    /// 32-bit unsigned integer value.
    U32(u32),
    /// 64-bit unsigned integer value.
    U64(u64),
}

macro_rules! into_spec_value {
    ($($variant:ident($ty:ty)),* $(,)?) => {$(
        impl From<$ty> for SpecializationValue {
            #[inline]
            fn from(value: $ty) -> Self {
                Self::$variant(value)
            }
        }
    )*};
}

into_spec_value! {
    Bool(bool),
    F32(f32),
    F64(f64),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
}

impl SpecializationValue {

    #[inline]
    fn into_literal(self) -> spirv::Literal {
        match self {
            Self::Bool(x) => spirv::Literal::Bool(x),
            Self::F16(x)  => spirv::Literal::F16(x),
            Self::F32(x)  => spirv::Literal::F32(x),
            Self::F64(x)  => spirv::Literal::F64(x),
            Self::I8(x)   => spirv::Literal::I8(x),
            Self::I16(x)  => spirv::Literal::I16(x),
            Self::I32(x)  => spirv::Literal::I32(x),
            Self::I64(x)  => spirv::Literal::I64(x),
            Self::U8(x)   => spirv::Literal::U8(x),
            Self::U16(x)  => spirv::Literal::U16(x),
            Self::U32(x)  => spirv::Literal::U32(x),
            Self::U64(x)  => spirv::Literal::U64(x),
        }
    }

    /// Converts `self` into native endianness bytes and returns a `(byte_array, len)` tuple.
    #[inline]
    pub fn as_bytes(&self) -> ([u8; 8], usize) {
        let mut bytes = [0; 8];
        macro_rules! as_bytes {
            ($x:ident) => {{
                let x = $x.to_ne_bytes();
                bytes[0..x.len()].copy_from_slice(&x);
                (bytes, x.len())
            }};
        }
        match self {
            Self::Bool(x) => {
                let x = *x as u32;
                as_bytes!(x)
            },
            Self::F16(x)  => as_bytes!(x),
            Self::F32(x)  => as_bytes!(x),
            Self::F64(x)  => as_bytes!(x),
            Self::I8(x)   => as_bytes!(x),
            Self::I16(x)  => as_bytes!(x),
            Self::I32(x)  => as_bytes!(x),
            Self::I64(x)  => as_bytes!(x),
            Self::U8(x)   => as_bytes!(x),
            Self::U16(x)  => as_bytes!(x),
            Self::U32(x)  => as_bytes!(x),
            Self::U64(x)  => as_bytes!(x),
        }
    }

    /// Checks if the type of this value matches `scalar_type`. If it does not match, an `Err`
    /// containing the [`ScalarType`] of this value is returned
    #[inline]
    pub fn matches_type(&self, scalar_type: ScalarType) -> Result<(), ScalarType> {
        macro_rules! matches_ty {
            ($scalar_type:ident, $expected:expr $(,)?) => {
                if $expected == $scalar_type {
                    Ok(())
                } else {
                    Err($expected)
                }
            };
        }
        match *self {
            Self::Bool(_) => if scalar_type == ScalarType::Bool{
                Ok(())
            } else {
                Err(ScalarType::Bool)
            },
            Self::F16(_) => matches_ty!(scalar_type, ScalarType::Float { width: 16 }),
            Self::F32(_) => matches_ty!(scalar_type, ScalarType::Float { width: 32 }),
            Self::F64(_) => matches_ty!(scalar_type, ScalarType::Float { width: 32 }),
            Self::I8(_) =>  matches_ty!(
                scalar_type,
                ScalarType::Int { width: 8, is_signed: true, },
            ),
            Self::I16(_) => matches_ty!(
                scalar_type,
                ScalarType::Int { width: 16, is_signed: true, },
            ),
            Self::I32(_) => matches_ty!(
                scalar_type,
                ScalarType::Int { width: 32, is_signed: true, },
            ),
            Self::I64(_) => matches_ty!(
                scalar_type,
                ScalarType::Int { width: 64, is_signed: true, },
            ),
            Self::U8(_) =>  matches_ty!(
                scalar_type,
                ScalarType::Int { width: 8,  is_signed: false, },
            ),
            Self::U16(_) => matches_ty!(
                scalar_type,
                ScalarType::Int { width: 16, is_signed: false, },
            ),
            Self::U32(_) => matches_ty!(
                scalar_type,
                ScalarType::Int { width: 32, is_signed: false, },
            ),
            Self::U64(_) => matches_ty!(
                scalar_type,
                ScalarType::Int { width: 64, is_signed: false, },
            ),
        }
    }
}

/// Specifies the `SpecId` and value of a specialization constant in a shader.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SpecializationEntry {
    /// The `SpecId` of the specialization constant.
    pub spec_id: u32,
    /// The value of the specialization constant.
    pub value: SpecializationValue,
}

/// Specifies parameters for [`ShaderStage`] creation.
///
/// This **can** be used to create a [`ShaderStage`] with [`Device::create_shader_stage`].
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct ShaderStageAttributes<'a> {
    /// An optional debug tag of this stage.
    pub tag: Option<&'a str>,
    /// The entry point of this stage.
    ///
    /// # Valid usage
    /// - The [`ShaderModule`] used to create this stage **must** have an entry point with the same
    ///   name and execution model as in this [`EntryPoint`]
    pub entry_point: EntryPoint<&'a str>,
    /// Specifies specialization constant `id/value` mappings.
    ///
    /// # Valid usage
    /// - For each entry:
    ///     - there **must** exist a specialization constant whose `SpecId` decoration matches
    ///       [`spec_id`], and whose type matches the type of the specified [`value`].
    ///
    /// [`spec_id`]: SpecializationEntry::spec_id
    /// [`value`]: SpecializationEntry::value
    pub specialization_entries: &'a [SpecializationEntry],
}

impl<'a> ShaderStageAttributes<'a> {

    /// Creates default attributes from an [`EntryPoint`].
    #[inline]
    pub fn from_entry_point(entry_point: EntryPoint<&'a str>) -> Self {
        Self {
            entry_point,
            tag: None,
            specialization_entries: &[],
        }
    }

    /// Sets the tag of the shader stage.
    #[inline]
    pub fn tag(mut self, tag: &'a str) -> Self {
        self.tag = Some(tag);
        self
    }

    /// Specifies specialization constant `id/value` mappings.
    ///
    /// # Valid usage
    /// - For each entry:
    ///     - if there exist a specialization constant whose `SpecId` decoration matches
    ///       [`spec_id`] its type **must** match the type of the specified [`value`], and
    ///     - the entry's `spec_id` **must** be unique within the set.
    ///
    /// [`spec_id`]: SpecializationEntry::spec_id
    /// [`value`]: SpecializationEntry::value
    #[inline]
    pub fn specialization_entries(
        mut self,
        entries: &'a [SpecializationEntry],
    ) -> Self {
        self.specialization_entries = entries;
        self
    }
}

struct Inner {
    module: ShaderModule,
    tag: Option<CompactStr>,
    entry_point: EntryPoint<CompactCStr>,
    resources: Vec32<ShaderResource>,
    spec_entries: Vec<SpecializationEntry>,
    push_constant_range: Option<PushConstantRange>,
    local_size: Option<LocalSize>,
    inputs: Vec<UserDefinedVariable>,
}

/// A shader stage in an entry point of a [`ShaderModule`].
///
/// To create a shader stage, use [`Device::create_shader_stage`].
///
/// # Examples
/// ``` rust
/// # use leimu::{
/// #   ShaderReflectArgs,
/// #   ShaderStageAttributes,
/// #   ShaderStage,
/// #   SpecializationEntry,
/// #   SpecializationValue,
/// # };
/// # let device: leimu::Device = {
/// #   return
/// # };
/// # let shader_module: leimu::ShaderModule = {
/// #   return;
/// # };
/// device.create_shader_stage(
///     shader_module,
///     ShaderStageAttributes::from_entry_point(
///         EntryPoint::Vertex("main")
///     ).specialization_entries(&[SpecializationEntry {
///         spec_id: 0,
///         value: 42u32.into(),
///     }]),
/// )
#[derive(Clone)]
pub struct ShaderStage {
    inner: Arc<Inner>,
}

impl ShaderStage {

    pub(crate) fn new(
        module: ShaderModule,
        attributes: ShaderStageAttributes,
        tmp_alloc: &impl Allocator,
    ) -> Result<Self, ShaderReflectError> {
        if let Some(tag) = attributes.tag {
            log::trace!("reflecting `ShaderStage` `{tag}`")
        }
        let spec_entries_mapped: Box<[_], _> = attributes
            .specialization_entries
            .iter()
            .map(|s| (s.spec_id, s.value.into_literal()))
            .collect_in(tmp_alloc).unwrap();
        let resolve_specialization = |id| {
            spec_entries_mapped
                .iter()
                .find_map(|entry| (entry.0 == id).then_some(entry.1))
        };
        let mut reflector = spirv::reflect::Reflector::new(
            spirv::Module::new(module.spirv())
                .map_err(|err| ShaderReflectError::ReflectError(err.into()))?,
            reflect::TargetEnvironment::Vulkan,
        )?;
        let exec_model = attributes.entry_point.execution_model;
        reflector.set_entry_point(
            attributes.entry_point.name,
            exec_model.into(),
        ).map_err(|_| ShaderReflectError::EntryPointNotFound(attributes.entry_point
            .map_name(ToString::to_string))
        )?;
        let mut resources = vec32![];
        for (resource_type, descriptor_type) in [
            (ResourceType::UniformBuffer, DescriptorType::UniformBuffer),
            (ResourceType::StorageBuffer, DescriptorType::StorageBuffer),
            //(ResourceType::InputAttachment, DescriptorType::InputAttachment), not supported for
            //now
            (ResourceType::StorageImage, DescriptorType::StorageImage),
            (ResourceType::CombinedImageSampler, DescriptorType::CombinedImageSampler),
            (ResourceType::SeparateImage, DescriptorType::SampledImage),
            (ResourceType::SeparateSampler, DescriptorType::Sampler),
            (ResourceType::UniformTexelBuffer, DescriptorType::UniformTexelBuffer),
            (ResourceType::StorageTexelBuffer, DescriptorType::StorageTexelBuffer)
        ] {
            for resource in reflector
                .resources_for_type(resource_type, resolve_specialization)
                .map_err(ShaderReflectError::ReflectError)?
            {
                let resource = resource.map_err(ShaderReflectError::ReflectError)?;
                let mut set = None;
                let mut binding = None;
                let mut non_writable = false;
                let mut non_readable = false;
                for dec in reflector.decorations(resource.variable_id) {
                    if let op::DecorationOperands::DescriptorSet { descriptor_set } = dec.decoration {
                        set = Some(descriptor_set);
                    } else if let op::DecorationOperands::Binding { binding_point } = dec.decoration {
                        binding = Some(binding_point);
                    } else if let op::DecorationOperands::NonWritable = dec.decoration {
                        non_writable = true;
                    } else if let op::DecorationOperands::NonReadable = dec.decoration {
                        non_readable = true;
                    }
                }
                let name = resource.name
                    .map(|str| str.as_str().into())
                    .unwrap_or_default();
                let Some(set) = set else {
                    return Err(ShaderReflectError::NoDescriptorSet(
                        name,
                    ))
                };
                let Some(binding) = binding else {
                    return Err(ShaderReflectError::NoDescriptorBinding(
                        name,
                    ))
                };
                let type_description = reflector
                    .type_description(resource.base_type_id, resolve_specialization)
                    .map_err(ShaderReflectError::ReflectError)?;
                let mut result = reflector
                    .module()
                    .get_result(type_description.id)
                    .ok_or(reflect::ReflectError::InvalidTypeId(type_description.id))?;
                let mut image_attributes = ShaderImageAttributes::empty();
                let mut image_format = Format::Undefined;
                if result.code() == op::Code::TYPE_IMAGE {
                    result.advance(6)?;
                    let sampled = result.read()?;
                    let format = op::ImageFormat
                        ::parse_one(&mut result)?;
                    image_format = match format {
                        op::ImageFormat::UNKNOWN => Format::Undefined,
                        op::ImageFormat::R8 => Format::R8_Unorm,
                        op::ImageFormat::R8SNORM => Format::R8_Snorm,
                        op::ImageFormat::R8UI => Format::R8_Uint,
                        op::ImageFormat::R8I => Format::R8_Sint,
                        op::ImageFormat::RG_8 => Format::R8g8_Unorm,
                        op::ImageFormat::RG_8_SNORM => Format::R8g8_Snorm,
                        op::ImageFormat::RG_8UI => Format::R8g8_Uint,
                        op::ImageFormat::RG_8I => Format::R8g8_Sint,
                        op::ImageFormat::RGBA_8 => Format::R8g8b8a8_Unorm,
                        op::ImageFormat::RGBA_8_SNORM => Format::R8g8b8a8_Snorm,
                        op::ImageFormat::RGBA_8UI => Format::R8g8b8a8_Uint,
                        op::ImageFormat::RGBA_8I => Format::R8g8b8a8_Sint,
                        op::ImageFormat::RGB_10_A2 => Format::A2b10g10r10_Unorm_Pack32,
                        op::ImageFormat::RGB_10A_2UI => Format::A2b10g10r10_Uint_Pack32,
                        op::ImageFormat::R16 => Format::R16_Unorm,
                        op::ImageFormat::R16SNORM => Format::R16_Snorm,
                        op::ImageFormat::R16UI => Format::R16_Uint,
                        op::ImageFormat::R16I => Format::R16_Sint,
                        op::ImageFormat::R16F => Format::R16_Sfloat,
                        op::ImageFormat::RG_16 => Format::R16g16_Unorm,
                        op::ImageFormat::RG_16_SNORM => Format::R16g16_Snorm,
                        op::ImageFormat::RG_16UI => Format::R16g16_Uint,
                        op::ImageFormat::RG_16I => Format::R16g16_Sint,
                        op::ImageFormat::RG_16F => Format::R16g16_Sfloat,
                        op::ImageFormat::RGBA_16 => Format::R16g16b16a16_Unorm,
                        op::ImageFormat::RGBA_16_SNORM => Format::R16g16b16a16_Snorm,
                        op::ImageFormat::RGBA_16UI => Format::R16g16b16a16_Uint,
                        op::ImageFormat::RGBA_16I => Format::R16g16b16a16_Sint,
                        op::ImageFormat::RGBA_16F => Format::R16g16b16a16_Sfloat,
                        op::ImageFormat::R32UI => Format::R32_Uint,
                        op::ImageFormat::R32I => Format::R32_Sint,
                        op::ImageFormat::R32F => Format::R32_Sfloat,
                        op::ImageFormat::RG_32UI => Format::R32g32_Uint,
                        op::ImageFormat::RG_32I => Format::R32g32_Sint,
                        op::ImageFormat::RG_32F => Format::R32g32_Sfloat,
                        op::ImageFormat::RGBA_32UI => Format::R32g32b32a32_Uint,
                        op::ImageFormat::RGBA_32I => Format::R32g32b32a32_Sint,
                        op::ImageFormat::RGBA_32F => Format::R32g32b32a32_Sfloat,
                        op::ImageFormat::R64UI => Format::R64_Uint,
                        op::ImageFormat::R64I => Format::R64_Sint,
                        op::ImageFormat::R11F_G11F_B10F => Format::B10g11r11_Ufloat_Pack32,
                        _ => Format::Undefined
                    };
                    if sampled == 2 {
                        if image_format == Format::Undefined {
                            image_attributes.set(ShaderImageAttributes::READ_WITHOUT_FORMAT, !non_readable);
                            image_attributes.set(ShaderImageAttributes::WRITE_WITHOUT_FORMAT, !non_writable);
                        }
                        image_attributes.set(ShaderImageAttributes::STORAGE_ATOMIC,
                            module.atomic_images()
                                .contains(&resource.variable_id)
                        );
                    }
                }
                resources.push(ShaderResource {
                    execution_model: exec_model,
                    set,
                    binding,
                    ty: descriptor_type,
                    name,
                    count: resource.count.into(),
                    struct_size: match type_description
                        .size_hint
                    {
                        x if matches!(x, reflect::TypeSizeHint::Static(_) | reflect::TypeSizeHint::Struct(_)) => {
                            Some(x)
                        },
                        _ => None,
                    },
                    image_attributes,
                    image_format,
                });
            }
        }
        let mut push_constant_range = None;
        for pc in reflector
            .resources_for_type(ResourceType::PushConstant, resolve_specialization)
            .map_err(ShaderReflectError::ReflectError)?
        {
            let pc = pc.map_err(ShaderReflectError::ReflectError)?;
            match push_constant_range {
                None => push_constant_range = Some(PushConstantRange {
                    execution_model: exec_model,
                    offset: pc.offset.unwrap(),
                    size: reflector
                        .type_description(pc.base_type_id, resolve_specialization)
                        .map_err(ShaderReflectError::ReflectError)?
                        .size_hint.declared() as u32,
                }),
                Some(_) => {
                    Err(ShaderReflectError::TooManyPushConstants)?
                },
            }
        }
        let mut inputs = vec![];
        for input in reflector
            .resources_for_type(ResourceType::Input, resolve_specialization)
            .map_err(ShaderReflectError::ReflectError)?
        {
            let input = input.map_err(ShaderReflectError::ReflectError)?;
            let mut loc = None;
            for dec in reflector.decorations(input.variable_id) {
                if let op::DecorationOperands::Location { location } = dec.decoration {
                    loc = Some(location);
                }
            }
            let Some(location) = loc else {
                continue;
            };
            let location_span = reflector
                .type_description(input.type_id, resolve_specialization)
                .map_err(ShaderReflectError::ReflectError)?
                .location_span.ok_or(ShaderReflectError::UnknownInputLocationSpan { location })?;
            inputs.push(UserDefinedVariable {
                location,
                location_span,
            });
        }
        inputs.sort_unstable_by_key(|i| i.location);
        for (i, current) in inputs.iter().enumerate().skip(1) {
            let prev = inputs[i - 1];
            if (prev.location..prev.location + prev.location_span)
                .contains(&current.location)
            {
                Err(ShaderReflectError::InputLocationOverlap {
                    duplicate_location: current.location,
                })?
            }
        }
        let mut spec_entries = attributes.specialization_entries.to_owned();
        spec_entries.sort_unstable_by_key(|s| s.spec_id);
        for (i, entry) in spec_entries.iter().enumerate().skip(1) {
            if spec_entries[i - 1].spec_id == entry.spec_id {
                Err(ShaderReflectError::SpecEntryDuplicates { spec_id: entry.spec_id, })?
            }
        }
        reflector
            .spec_constants()
            .filter_map(Result::ok)
            .try_for_each(|spec| {
                if let Some(entry) = spec_entries
                    .iter()
                    .find(|entry| entry.spec_id == spec.spec_id)
                    && let Err(expected) = entry.value.matches_type(spec.ty)
                {
                    Err(ShaderReflectError::MismatchedSpecScalarType {
                        expected,
                        found: spec.ty,
                    })
                } else {
                    Ok(())
                }
            })?;
        let local_size = reflector
            .local_size(resolve_specialization)
            .ok().and_then(|s| s)
            .map(|s| {
                LocalSize { x: s.x, y: s.y, z: s.z, }
            });
        if let Some(tag) = attributes.tag {
            log::trace!("created `ShaderStage` `{tag}`")
        }
        Ok(Self {
            inner: Inner {
                module,
                spec_entries,
                tag: attributes.tag.map(CompactStr::new),
                entry_point: attributes.entry_point.map_name(|name| {
                    let mut name_bytes = name.as_bytes().to_owned();
                    name_bytes.push(0);
                    CompactCStr::new(::core::ffi::CStr
                        ::from_bytes_until_nul(&name_bytes)
                        .unwrap()
                    )
                }),
                resources,
                push_constant_range,
                local_size,
                inputs,
            }.arced()
        })
    }

    /// Returns a reference to the [`ShaderModule`] used to create this shader.
    #[inline]
    pub fn module(&self) -> &ShaderModule {
        &self.inner.module
    }

    /// Returns the debug tag of this shader.
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        self.inner.tag.as_deref()
    } 

    /// Gets the entry point of this shader.
    #[inline]
    pub fn entry_point(&self) -> EntryPoint<&CStr> {
        self.inner.entry_point.as_deref()
    }

    /// Returns a slice over all [resources] in this shader.
    ///
    /// [resources]: ShaderResource
    #[inline]
    pub fn resources(&self) -> &[ShaderResource] {
        &self.inner.resources
    }
    
    /// Returns the push constant range of this shader, if any.
    #[inline]
    pub fn push_constant_range(&self) -> Option<PushConstantRange> {
        self.inner.push_constant_range
    }

    /// Returns a slice over the `SpecId`s and types of all specialization constants in this shader.
    #[inline]
    pub fn specialization_entries(&self) -> &[SpecializationEntry] {
        &self.inner.spec_entries
    }

    /// Returns the `LocalSize` or `LocalSizeId` execution mode of the shader stage.
    #[inline]
    pub fn local_size(&self) -> Option<LocalSize> {
        self.inner.local_size
    }

    /// Returns an iterator over `Input` variables with the `Location` decoration.
    #[inline]
    pub fn inputs(&self) -> &[UserDefinedVariable] {
        &self.inner.inputs
    }
}
