use core::{
    ptr::NonNull,
    alloc::Layout,
    slice,
};

use smallvec::SmallVec;

use tuhka::vk;

use spirv_tools::val;

use val::Validator;

use crate::*;

use sync::{
    atomic::{self, AtomicU64},
};

use mem::pack::{pack_alloc, pack_block};

use spirv::{op, WordExt, reflect};

use super::capability::*;

/// Specifies parameters for creating an [`ShaderModule`].
///
/// This **can** be used to create a [`ShaderModule`] with [`Device::create_shader_module`].
pub struct ShaderModuleAttributes<'a> {
    /// The debug tag of this shader module.
    pub tag: Option<&'a str>,
    /// The SPIR-V bytecode of this shader module.
    ///
    /// # Valid usage
    /// Valid usage of SPIR-V for Vulkan is described in detail in the Vulkan docs. The bytecode
    /// is validated through the [`spirv_tools`] crate with additional validation done in the
    /// reflection stage.
    pub spirv: &'a [u32],
}

impl ShaderModuleAttributes<'_> {

    /// Calculates how much extra (CPU) memory the created [`ShaderModule`] will allocate.
    #[inline]
    pub fn calculate_allocation_size(&self) -> usize {
        size_of_val(self.spirv)
    }
}

struct Inner {
    device: Device,
    handle: vk::ShaderModule,
    ref_count: AtomicU64,
    atomic_images: NonNull<[reflect::Id]>,
    spirv: NonNull<[u32]>,
    tag: Option<NonNull<[u8]>>,
    pack_layout: Layout,
}

/// A SPIR-V shader module.
pub struct ShaderModule {
    inner: NonNull<Inner>,
    allocator: AnyAllocator,
}

unsafe impl Send for ShaderModule {}
unsafe impl Sync for ShaderModule {}

impl ShaderModule {

    pub(crate) fn new(
        device: Device,
        attributes: ShaderModuleAttributes<'_>,
        allocator: AnyAllocator,
    ) -> Result<Self, ShaderValidationError> {
        if let Some(tag) = attributes.tag {
            log::trace!("validating parameters for `ShaderModule` `{tag}`");
        }
        let version =
            device
            .gpu_info()
            .api_version;
        let target_env =
            if version >= VULKAN_API_VERSION_1_4 {
                spirv_tools::TargetEnv::Vulkan_1_4
            } else if version >= VULKAN_API_VERSION_1_3 {
                spirv_tools::TargetEnv::Vulkan_1_3
            } else if version >= VULKAN_API_VERSION_1_2 {
                spirv_tools::TargetEnv::Vulkan_1_2
            } else if version >= VULKAN_API_VERSION_1_1 {
                spirv_tools::TargetEnv::Vulkan_1_1
            } else {
                spirv_tools::TargetEnv::Vulkan_1_0
            };
        let validator = val::create(Some(target_env));
        let opts = val::ValidatorOptions {
            relax_struct_store: false,
            relax_logical_pointer: false,
            before_legalization: false,
            relax_block_layout: None,
            uniform_buffer_standard_layout: device
                .get_feature(vk_12::uniform_buffer_standard_layout::NAME)
                .is_some(),
            scalar_block_layout: device
                .get_feature(vk_12::scalar_block_layout::NAME)
                .is_some(),
            skip_block_layout: false,
            max_limits: vec![],
        };
        validator
            .validate(attributes.spirv, Some(opts))?;
        let mut module = leimu_spirv::Module
            ::new(attributes.spirv)?;
        let [_, major, minor, _] = module.version().to_be_bytes();
        let spirv_version = Version::new(0, major as u32, minor as u32, 0);
        if (device.gpu_info().api_version < VULKAN_API_VERSION_1_3
            && spirv_version > Version::new(0, 1, 5, 0))
            || spirv_version > Version::new(0, 1, 6, 0)
        {
            Err(ShaderValidationError::SpirvVersionNotSupported(spirv_version))?
        }
        let mut capabilities: SmallVec<[op::Capability; 7]> = SmallVec::new();
        let mut atomic_inst_ptr_types = SmallVec::new();
        let mut non_uniform_rotate = SmallVec::<[_; 13]>::new();
        let mut atomic_images = SmallVec::<[_; 13]>::new();
        let mut parse_err = None;
        let mut other_err = None;
        module.parse_full_capture_inst(|module, mut inst| {
            macro_rules! handle_result {
                ($res:expr) => {
                    match $res {
                        Ok(v) => v,
                        Err(e) => {
                            parse_err = Some(e);
                            return;
                        },
                    }
                };
            }
            macro_rules! get_result {
                ($id:expr) => {
                    match module.get_result($id) {
                        Some(r) => r,
                        None => {
                            parse_err = Some(spirv::ParseError::InvalidIdResult($id));
                            return;
                        },
                    }
                };
            }
            if inst.code() == op::Code::CAPABILITY {
                capabilities.push(handle_result!(op::Capability::parse_one(&mut inst)));
                return
            }
            let code = inst.code();
            if let Some(mut result) = if matches!(code,
                op::Code::ATOMIC_LOAD
                | op::Code::ATOMIC_EXCHANGE
                | op::Code::ATOMIC_COMPARE_EXCHANGE
                | op::Code::ATOMIC_IINCREMENT
                | op::Code::ATOMIC_IDECREMENT
                | op::Code::ATOMIC_IADD
                | op::Code::ATOMIC_ISUB
                | op::Code::ATOMIC_SMIN
                | op::Code::ATOMIC_UMIN
                | op::Code::ATOMIC_SMAX
                | op::Code::ATOMIC_UMAX
                | op::Code::ATOMIC_AND
                | op::Code::ATOMIC_OR
                | op::Code::ATOMIC_XOR
                | op::Code::ATOMIC_FMIN_EXT
                | op::Code::ATOMIC_FMAX_EXT
                | op::Code::ATOMIC_FADD_EXT
            ) {
                handle_result!(inst.advance(2));
                let pointer = handle_result!(op::IdRef::parse_one(&mut inst));
                Some(get_result!(pointer))
            } else if inst.code() == op::Code::ATOMIC_STORE {
                let pointer = handle_result!(op::IdRef::parse_one(&mut inst));
                Some(get_result!(pointer))
            } else {
                None
            } {
                assert!(result.code().get_inst_info().has_id_result_type);
                atomic_inst_ptr_types.push((code, handle_result!(op::IdRef::parse_one(&mut result))));
                return
            }
            if code == op::Code::IMAGE_TEXEL_POINTER {
                handle_result!(inst.advance(2));
                let mut image = handle_result!(op::IdRef::parse_one(&mut inst));
                let mut result = get_result!(image);
                loop {
                    match result.code() {
                        op::Code::VARIABLE => break,
                        op::Code::ACCESS_CHAIN => {
                            handle_result!(result.advance(2));
                            image = handle_result!(op::IdRef::parse_one(&mut result));
                            result = get_result!(image);
                        },
                        op::Code::PTR_ACCESS_CHAIN => {
                            handle_result!(result.advance(2));
                            image = handle_result!(op::IdRef::parse_one(&mut result));
                            result = get_result!(image);
                        },
                        op::Code::LOAD => {
                            handle_result!(result.advance(2));
                            image = handle_result!(op::IdRef::parse_one(&mut result));
                            result = get_result!(image);
                        },
                        op::Code::COPY_OBJECT => {
                            handle_result!(result.advance(2));
                            image = handle_result!(op::IdRef::parse_one(&mut result));
                            result = get_result!(image);
                        },
                        op::Code::COPY_MEMORY => {
                            handle_result!(result.advance(1));
                            image = handle_result!(op::IdRef::parse_one(&mut result));
                            result = get_result!(image);
                        },
                        x => {
                            other_err = Some(format!(
                                "invalid `OpImageTexelPointer` `image` operand source instruction `{x}`"
                            ));
                        },
                    }
                }
                atomic_images.push(image);
                return
            }
            if code == op::Code::GROUP_NON_UNIFORM_ROTATE_KHR {
                handle_result!(inst.advance(1));
                non_uniform_rotate.push(handle_result!(op::IdRef::parse_one(&mut inst)));
            }
        })?;
        if let Some(parse_err) = parse_err {
            Err(parse_err)?
        }
        if let Some(other_err) = other_err {
            Err(ShaderValidationError::ValidationError(other_err))?
        }
        atomic_images.sort();
        atomic_images.dedup();
        let mut query_args = QueryArgs {
            module,
            atomic_inst_ptr_types,
        };
        for capability in capabilities {
            if let Some(query) = CAPABILITY_QUERIES.get(&capability) {
                (query)(&device, &mut query_args).map_err(|message| ShaderValidationError::CapabilityNotSupported {
                    capability,
                    message: Some(message)
                })?;
            } else {
                Err(ShaderValidationError::CapabilityNotSupported { capability, message: None })?
            }
        }
        for &(code, type_id) in &query_args.atomic_inst_ptr_types
        {
            let mut result_type = query_args.module
                .get_result(type_id)
                .ok_or(spirv::ParseError::InvalidIdResult(type_id))?;
            result_type.advance(1)?;
            let storage_class = op::StorageClass::parse_one(&mut result_type)?;
            let type_id = op::IdRef::parse_one(&mut result_type)?;
            let mut ty = query_args.module
                .get_result(type_id)
                .ok_or(spirv::ParseError::InvalidIdResult(type_id))?;
            if !matches!(code, op::Code::ATOMIC_FADD_EXT | op::Code::ATOMIC_FMAX_EXT | op::Code::ATOMIC_FMIN_EXT) {
                continue;
            }
            if ty.code() == op::Code::TYPE_FLOAT
            {
                if !matches!(code,
                    op::Code::ATOMIC_EXCHANGE
                    | op::Code::ATOMIC_LOAD
                    | op::Code::ATOMIC_STORE
                ) {
                    Err(format!(
                        "the atomic operation `{code}` is not supported for floating-point values",
                    ))?
                }
                ty.advance(1)?;
                let width = ty.read()?;
                if width == 16 {
                    Err("atomic operations on 16-bit floating-point memory are not supported"
                        .to_string()
                    )?
                } else if width == 32 {
                    match storage_class {
                        op::StorageClass::WORKGROUP => {
                            if !device
                                .is_feature_enabled(vk_ext::shader_shared_float32_atomics::NAME)
                            {
                                Err(format!(
                                    "`{code}` used on 32-bit floating-point `Workgroup` storage class memory, but the {}",
                                    "`vk_ext::shader_shared_float32_atomics` feature is not enabled"
                                ))?
                            }
                        },
                        op::StorageClass::IMAGE => {
                            if !device
                                .is_feature_enabled(vk_ext::shader_image_float32_atomics::NAME)
                            {
                                Err(format!(
                                    "`{code}` used on 32-bit floating-point `Image` storage class memory, but the {}",
                                    "`vk_ext::shader_image_float32_atomics` feature is not enabled"
                                ))?
                            }
                        },
                        _ => if !device
                            .is_feature_enabled(vk_ext::shader_buffer_float32_atomics::NAME)
                        {
                            Err(format!(
                                "`{code}` used on 32-bit floating-point buffer memory, but the {}",
                                "`vk_ext::shader_buffer_float32_atomics` feature is not enabled",
                            ))?
                        }
                    }
                } else if width == 64 {
                    match storage_class {
                        op::StorageClass::WORKGROUP => {
                            if !device
                                .is_feature_enabled(vk_ext::shader_shared_float64_atomics::NAME)
                            {
                                Err(format!(
                                    "`{code}` used on 64-bit floating-point `Workgroup` storage class memory, but the {}",
                                    "`vk_ext::shader_shared_float64_atomics` feature is not enabled"
                                ))?
                            }
                        },
                        op::StorageClass::IMAGE => {
                            Err(format!(
                                "`{code}` used on 64-bit floating-point `Image` storage class memory, which is not supported"
                            ))?
                        },
                        _ => if !device
                            .is_feature_enabled(vk_ext::shader_buffer_float64_atomics::NAME)
                        {
                            Err(format!(
                                "`{code}` used on 64-bit floating-point buffer memory, but the {}",
                                "`vk_ext::shader_buffer_float64_atomics` feature is not enabled",
                            ))?
                        }
                    }
                } else {
                    panic!("unsupported floating-point width `{width}")
                }
            }
        }
        if !device
            .is_feature_enabled(vk_14::shader_subgroup_rotate_clustered::NAME)
        {
            for id_ref in non_uniform_rotate {
                let mut inst = query_args.module
                    .get_result(id_ref)
                    .ok_or(spirv::ParseError::InvalidIdResult(id_ref))?;
                // skip to `ClusterSize` operand
                inst.advance(5)?;
                if inst.read().is_ok() {
                    Err(
                        format!(
                            "the `vk_14::shader_subgroup_rotate_clustered` feature is not enabled, but {}",
                            "`OpGroupNonUniformRotateKHR` has the `ClusterSize` operand specified"
                        )
                    )?
                }
            }
        }
        let create_info = vk::ShaderModuleCreateInfo::default()
            .code_size(size_of_val(attributes.spirv))
            .code(attributes.spirv);
        let handle = unsafe {
            device.use_allocation_callbacks(|allocator| {
                device.functions()
                    .create_shader_module(&create_info, allocator)
            }).map_err(|err| VulkanError {
                function: "vkCreateShaderModule",
                err,
            })
        }?;
        let mut inner = NonNull::dangling();
        let mut tag_ptr = None;
        let (pack_allocation, mut spirv, mut atomic_images_ptr) = 
            if let Some(tag) = attributes.tag {
                let mut no_slice_spirv = NonNull::dangling();
                let mut no_slice_atomic_images = NonNull::dangling();
                let mut no_slice_tag = NonNull::dangling();
                let allocation = pack_alloc(
                    &allocator,
                    [
                        pack_block(&mut inner, 1).unwrap(),
                        pack_block(&mut no_slice_spirv, attributes.spirv.len()).unwrap(),
                        pack_block(&mut no_slice_atomic_images, atomic_images.len()).unwrap(),
                        pack_block(&mut no_slice_tag, tag.len()).unwrap(),
                    ],
                ).expect("allocation failed");
                let spirv = NonNull::slice_from_raw_parts(
                    no_slice_spirv,
                    attributes.spirv.len()
                );
                let atomic_images = NonNull::slice_from_raw_parts(
                    no_slice_atomic_images,
                    atomic_images.len()
                );
                unsafe {
                    tag.as_ptr()
                        .copy_to_nonoverlapping(
                            no_slice_tag.as_ptr(),
                            tag.len(),
                        );
                    tag_ptr = Some(NonNull::slice_from_raw_parts(
                        no_slice_tag,
                        tag.len()
                    ))
                }
                (allocation, spirv, atomic_images)
            } else {
                let mut no_slice_spirv = NonNull::dangling();
                let mut no_slice_atomic_images = NonNull::dangling();
                let allocation = pack_alloc(
                    &allocator,
                    [
                        pack_block(&mut inner, 1).unwrap(),
                        pack_block(&mut no_slice_spirv, attributes.spirv.len()).unwrap(),
                        pack_block(&mut no_slice_atomic_images, atomic_images.len()).unwrap(),
                    ],
                ).expect("allocation failed");
                let spirv = NonNull::slice_from_raw_parts(
                    no_slice_spirv,
                    attributes.spirv.len()
                );
                let atomic_images = NonNull::slice_from_raw_parts(
                    no_slice_atomic_images,
                    atomic_images.len()
                );
                (allocation, spirv, atomic_images)
            };
        assert!(pack_allocation.0.addr() == inner.addr());
        unsafe {
            spirv.as_mut()
                .copy_from_slice(attributes.spirv);
            atomic_images_ptr.as_mut()
                .copy_from_slice(&atomic_images);
            inner.write(Inner {
                device,
                handle,
                ref_count: AtomicU64::new(1),
                atomic_images: atomic_images_ptr,
                spirv,
                tag: tag_ptr,
                pack_layout: pack_allocation.1,
            });
        }
        if let Some(tag) = attributes.tag {
            log::trace!("created `ShaderModule` `{tag}`")
        }
        Ok(Self {
            inner,
            allocator,
        })
    }
    
    #[inline]
    unsafe fn inner(&self) -> &Inner {
        unsafe {
            self.inner.as_ref()
        }
    }

    /// Gets the [`Device`] used to create this module.
    #[inline]
    pub fn device(&self) -> &Device {
        unsafe {
            &self.inner().device
        }
    }

    /// Gets the debug tag of this module.
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        unsafe {
            self.inner().tag.map(|ptr| {
                str::from_utf8_unchecked(
                    slice::from_raw_parts(
                        ptr.cast().as_ptr(),
                        ptr.len(),
                    )
                )
            })
        }
    }

    /// Gets the SPIR-V bytecode used to create this module.
    #[inline]
    pub fn spirv(&self) -> &[u32] {
        unsafe {
            slice::from_raw_parts(
                self.inner().spirv.cast().as_ptr(),
                self.inner().spirv.len(),
            )
        }
    }

    /// Returns an iterator over SPIR-V IDs of image `OpVariable` instructions that are used in
    /// atomic operations.
    #[inline]
    pub fn atomic_images(&self) -> &[reflect::Id] {
        unsafe {
            self.inner().atomic_images.as_ref()
        }
    }

    /// Creates a [`ShaderStage`] from this module.
    ///
    /// The valid usages of 
    #[inline]
    pub fn create_stage(
        &self,
        attributes: ShaderStageAttributes<'_>,
    ) -> Result<ShaderStage, ShaderReflectError> {
        self.device().use_tmp_alloc(|arena| {
            ShaderStage::new(
                self.clone(),
                attributes,
                arena,
            )
        })
    }

    #[inline]
    pub(crate) fn handle(&self) -> vk::ShaderModule {
        unsafe {
            self.inner().handle
        }
    }
}

impl Clone for ShaderModule {
    
    #[inline]
    fn clone(&self) -> Self {
        unsafe {
            self.inner.as_ref().ref_count
                .add(1, atomic::Ordering::AcqRel);
        }
        Self {
            inner: self.inner,
            allocator: self.allocator.clone(),
        }
    }
}

impl Drop for ShaderModule {

    #[inline]
    fn drop(&mut self) {
        unsafe {
            let ref_count = self.inner.as_ref()
                .ref_count
                .fetch_sub(1, atomic::Ordering::AcqRel);
            if ref_count == 1 {
                let pack_layout = self.inner.as_ref().pack_layout;
                self.device().use_allocation_callbacks(|allocator| {
                    self.device()
                        .functions()
                        .destroy_shader_module(
                            self.inner().handle,
                            allocator
                        );
                });
                self.inner.drop_in_place();
                if let Some(tag) = self.tag() {
                    log::trace!("destroyed `ShaderModule` `{tag}`")
                }
                self.allocator
                    .deallocate(self.inner.cast(), pack_layout);
            }
        }
    }
}
