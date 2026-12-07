use bytemuck::{
    CheckedBitPattern,
    Zeroable,
    ByteEq,
    ByteHash,
    NoUninit,
};

use crate::*;


/// An enumeration of [pipeline states][crate::pipeline_state].
#[repr(i32)]
#[derive(Clone, Copy, Debug, CheckedBitPattern, Zeroable, ByteEq, ByteHash)]
pub enum DynamicState {
    /// The [`kind`][1] of [`LineWidth`][pipeline_state::LineWidth].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    LineWidth = 0,
    /// The [`kind`][1] of [`DepthBias`][pipeline_state::DepthBias].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthBias,
    /// The [`kind`][1] of [`BlendConstants`][pipeline_state::BlendConstants].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    BlendConstants,
    /// The [`kind`][1] of [`DepthBounds`][pipeline_state::DepthBounds].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthBounds,
    /// The [`kind`][1] of [`StencilCompareMask`][pipeline_state::StencilCompareMask].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    StencilCompareMask,
    /// The [`kind`][1] of [`StencilWriteMask`][pipeline_state::StencilWriteMask].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    StencilWriteMask,
    /// The [`kind`][1] of [`StencilReference`][pipeline_state::StencilReference].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    StencilReference,
    /// The [`kind`][1] of [`CullMode`][pipeline_state::CullMode].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    CullMode,
    /// The [`kind`][1] of [`FrontFace`][pipeline_state::FrontFace].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    FrontFace,
    /// The [`kind`][1] of [`PrimitiveTopology`][pipeline_state::PrimitiveTopology].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    PrimitiveTopology,
    /// The [`kind`][1], whose state is determined with either by [`VertexInput`] state, or
    /// dynamically by [`cmd_bind_vertex_buffers`].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    /// [`VertexInput`]: pipeline_state::VertexInput
    VertexInputBindingStride,
    /// The [`kind`][1] of [`DepthTestEnable`][pipeline_state::DepthTestEnable].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthTestEnable,
    /// The [`kind`][1] of [`DepthWriteEnable`][pipeline_state::DepthWriteEnable].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthWriteEnable,
    /// The [`kind`][1] of [`DepthCompareOp`][pipeline_state::DepthCompareOp].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthCompareOp,
    /// The [`kind`][1] of [`DepthBoundsTestEnable`][pipeline_state::DepthBoundsTestEnable].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthBoundsTestEnable,
    /// The [`kind`][1] of [`StencilTestEnable`][pipeline_state::StencilTestEnable].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    StencilTestEnable,
    /// The [`kind`][1] of [`StencilOp`][pipeline_state::StencilOp].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    StencilOp,
    /// The [`kind`][1] of [`RasterizerDiscardEnable`][pipeline_state::RasterizerDiscardEnable].
    ///
    /// This **can** be dynamic if the [`vk_13::extended_dynamic_state2`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    RasterizerDiscardEnable,
    /// The [`kind`][1] of [`DepthBiasEnable`][pipeline_state::DepthBiasEnable].
    ///
    /// This **can** be dynamic if the [`vk_13::extended_dynamic_state2`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthBiasEnable,
    /// The [`kind`][1] of [`PrimitiveRestartEnable`][pipeline_state::PrimitiveRestartEnable].
    ///
    /// This **can** be dynamic if the [`vk_13::extended_dynamic_state2`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    PrimitiveRestartEnable,
    /// The [`kind`][1] of [`LineStipple`][pipeline_state::LineStipple].
    ///
    /// This **can** always be dynamic.
    ///
    /// [1]: PipelineStateObject::KIND
    LineStipple,
    /// The [`kind`][1] of [`VertexInput`][pipeline_state::VertexInput].
    ///
    /// This **can** be dynamic if the [`vk_ext::vertex_input_dynamic_state`] feature is
    /// enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    VertexInput,
    /// The [`kind`][1] of [`LogicOp`][pipeline_state::LogicOp].
    ///
    /// This **can** be dynamic if the [`vk_ext::extended_dynamic_state2_logic_op`] feature
    /// is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    LogicOp,
    /// The [`kind`][1] of [`DepthClampEnable`][pipeline_state::DepthClampEnable].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_depth_clamp_enable`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    DepthClampEnable,
    /// The [`kind`][1] of [`PolygonMode`][pipeline_state::PolygonMode].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_polygon_mode`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    PolygonMode,
    /// The [`kind`][1] of [`RasterizationSamples`][pipeline_state::RasterizationSamples].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_rasterization_samples`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    RasterizationSamples,
    /// The [`kind`][1] of [`SampleMask`][pipeline_state::SampleMask].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_rasterization_samples`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    SampleMask,
    /// The [`kind`][1] of [`AlphaToCoverageEnable`][pipeline_state::AlphaToCoverageEnable].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_alpha_to_coverage_enable`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    AlphaToCoverageEnable,
    /// The [`kind`][1] of [`AlphaToOneEnable`][pipeline_state::AlphaToOneEnable].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_alpha_to_one_enable`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    AlphaToOneEnable,
    /// The [`kind`][1] of [`LogicOpEnable`][pipeline_state::LogicOpEnable].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_logic_op_enable`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    LogicOpEnable,
    /// The [`kind`][1] of [`ColorBlendEnable`][pipeline_state::ColorBlendEnable].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_color_blend_enable`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    ColorBlendEnable,
    /// The [`kind`][1] of [`ColorBlendEquation`][pipeline_state::ColorBlendEquation].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_color_blend_equation`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    ColorBlendEquation,
    /// The [`kind`][1] of [`ColorWriteMask`][pipeline_state::ColorWriteMask].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_color_write_mask`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    ColorWriteMask,
    /// The [`kind`][1] of [`LineRasterizationMode`][pipeline_state::LineRasterizationMode].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_line_rasterization_mode`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    LineRasterizationMode,
    /// The [`kind`][1] of [`LineStippleEnable`][pipeline_state::LineStippleEnable].
    ///
    /// This **can** be dynamic if the
    /// [`vk_ext::extended_dynamic_state3_line_stipple_enable`] feature is enabled.
    ///
    /// [1]: PipelineStateObject::KIND
    LineStippleEnable,
}
unsafe impl NoUninit for DynamicState {}
impl DynamicState {

    /// The number of variants in this enum.
    pub const VARIANT_COUNT: usize = Self::LineStippleEnable as usize + 1;
}
impl From<DynamicState> for tuhka::vk::DynamicState {
    
    #[inline]
    fn from(value: DynamicState) -> Self {
        use tuhka::vk;
        static STATES: [vk::DynamicState; DynamicState::VARIANT_COUNT] = {
            use DynamicState::*;
            let mut states = [vk::DynamicState::from_raw(0); DynamicState::VARIANT_COUNT];
            states[LineWidth as usize]                  = vk::DynamicState::LINE_WIDTH;
            states[DepthBias as usize]                  = vk::DynamicState::DEPTH_BIAS;
            states[BlendConstants as usize]             = vk::DynamicState::BLEND_CONSTANTS;
            states[DepthBounds as usize]                = vk::DynamicState::DEPTH_BOUNDS;
            states[StencilCompareMask as usize]         = vk::DynamicState::STENCIL_COMPARE_MASK;
            states[StencilWriteMask as usize]           = vk::DynamicState::STENCIL_WRITE_MASK;
            states[StencilReference as usize]           = vk::DynamicState::STENCIL_REFERENCE;
            states[CullMode as usize]                   = vk::DynamicState::CULL_MODE;
            states[FrontFace as usize]                  = vk::DynamicState::FRONT_FACE;
            states[PrimitiveTopology as usize]          = vk::DynamicState::PRIMITIVE_TOPOLOGY;
            states[VertexInputBindingStride as usize]   = vk::DynamicState::VERTEX_INPUT_BINDING_STRIDE;
            states[DepthTestEnable as usize]            = vk::DynamicState::DEPTH_TEST_ENABLE;
            states[DepthWriteEnable as usize]           = vk::DynamicState::DEPTH_WRITE_ENABLE;
            states[DepthCompareOp as usize]             = vk::DynamicState::DEPTH_COMPARE_OP;
            states[DepthBoundsTestEnable as usize]      = vk::DynamicState::DEPTH_BOUNDS_TEST_ENABLE;
            states[StencilTestEnable as usize]          = vk::DynamicState::STENCIL_TEST_ENABLE;
            states[StencilOp as usize]                  = vk::DynamicState::STENCIL_OP;
            states[RasterizerDiscardEnable as usize]    = vk::DynamicState::RASTERIZER_DISCARD_ENABLE;
            states[DepthBiasEnable as usize]            = vk::DynamicState::DEPTH_BIAS_ENABLE;
            states[PrimitiveRestartEnable as usize]     = vk::DynamicState::PRIMITIVE_RESTART_ENABLE;
            states[LineStipple as usize]                = vk::DynamicState::LINE_STIPPLE_EXT;
            states[VertexInput as usize]                = vk::DynamicState::VERTEX_INPUT_EXT;
            //states[PatchControlPoints as usize]         = vk::DynamicState::PATCH_CONTROL_POINTS_EXT;
            states[LogicOp as usize]                    = vk::DynamicState::LOGIC_OP_EXT;
            //states[TessellationDomainOrigin as usize]   = vk::DynamicState::TESSELLATION_DOMAIN_ORIGIN_EXT;
            states[DepthClampEnable as usize]           = vk::DynamicState::DEPTH_CLAMP_ENABLE_EXT;
            states[PolygonMode as usize]                = vk::DynamicState::POLYGON_MODE_EXT;
            states[RasterizationSamples as usize]       = vk::DynamicState::RASTERIZATION_SAMPLES_EXT;
            states[SampleMask as usize]                 = vk::DynamicState::SAMPLE_MASK_EXT;
            states[AlphaToCoverageEnable as usize]      = vk::DynamicState::ALPHA_TO_COVERAGE_ENABLE_EXT;
            states[AlphaToOneEnable as usize]           = vk::DynamicState::ALPHA_TO_ONE_ENABLE_EXT;
            states[LogicOpEnable as usize]              = vk::DynamicState::LOGIC_OP_ENABLE_EXT;
            states[ColorBlendEnable as usize]           = vk::DynamicState::COLOR_BLEND_ENABLE_EXT;
            states[ColorBlendEquation as usize]         = vk::DynamicState::COLOR_BLEND_EQUATION_EXT;
            states[ColorWriteMask as usize]             = vk::DynamicState::COLOR_WRITE_MASK_EXT;
            states[LineRasterizationMode as usize]      = vk::DynamicState::LINE_RASTERIZATION_MODE_EXT;
            states[LineStippleEnable as usize]          = vk::DynamicState::LINE_STIPPLE_ENABLE_EXT;
            states
        };
        STATES[value as usize]
    }
}

pub(crate) struct PipelineStateContextDynamic<'a> {
    pub dynamic_states: &'a PipelineDynamicStates,
}

impl PipelineStateContextDynamic<'_> {

    #[inline]
    pub fn is_state_dynamic(&self, kind: DynamicState) -> bool {
        self.dynamic_states.has_state(kind)
    }
}

#[allow(unused)]
pub(crate) enum PipelineStateContextInner<'a> {
    Dynamic(PipelineStateContextDynamic<'a>),
    Static,
}

#[allow(unused)]
impl<'a> PipelineStateContextInner<'a> {

    #[inline]
    pub(crate) fn is_dynamic_and(&self, f: impl Fn(&PipelineStateContextDynamic) -> bool) -> bool {
        if let Self::Dynamic(d) = self
        {
            f(d)
        } else {
            false
        }
    }

    #[inline]
    pub(crate) fn is_dynamic(&self) -> bool {
        self.get_dynamic().is_some()
    }

    #[inline]
    pub fn get_dynamic(&self) -> Option<&PipelineStateContextDynamic<'a>> {
        if let Self::Dynamic(d) = self {
            Some(d)
        } else {
            None
        }
    }

    #[inline]
    pub fn get_dynamic_mut(&mut self) -> Option<&mut PipelineStateContextDynamic<'a>> {
        if let Self::Dynamic(d) = self {
            Some(d)
        } else {
            None
        }
    }
}

/// The context in which to check for the validity of [`pipeline_state`].
pub struct PipelineStateContext<'a> {
    pub(crate) inner: PipelineStateContextInner<'a>,
    pub(crate) color_attachment_count: u32,
    pub(crate) line_rasterization_mode: LineRasterizationMode,
    pub(crate) stippled_lines: bool,
    pub(crate) vertex_input_variables: &'a [UserDefinedVariable],
    pub(crate) deny_non_zero_first_instance: bool,
}

impl<'a> PipelineStateContext<'a> {

    #[inline]
    pub(crate) fn inner(&self) -> &PipelineStateContextInner<'a> {
        &self.inner
    }
}

/// A trait for [`pipeline_state`] objects.
pub(crate) trait PipelineStateObject: Default + Clone {

    /// The [`DynamicState`] kind of this state..
    const KIND: DynamicState;

    /// Returns [`KIND`][Self::KIND].
    #[inline]
    fn kind(&self) -> DynamicState {
        Self::KIND
    }

    /// Checks the validity of this state in `ctx`.
    fn check_validity(
        &self,
        device: &Device,
        ctx: &mut PipelineStateContext,
    ) -> Result<(), Error>;

    /// Set this state dynamically
    ///
    /// Panics if allocation with `allocator` fails.
    ///
    /// # Safety
    /// This does not check for validity of usage, just records the command.
    unsafe fn cmd_set_dynamic(
        &self,
        device: &Device,
        command_buffer: &CommandBuffer,
        allocator: &dyn Allocator,
    );
}

macro_rules! state {
    (
        $(#[$meta:meta])+
        pub struct $name:ident {$(
            $(#[doc = $field_doc:literal])+
            #[default($field_default:expr, $field_default_str:expr)]
            pub $field_name:ident: $field_ty:ty,
        )*}

        fn check_validity($self_ref_1:tt $self_1:ident, $($arg_name_1:ident: $arg_ty_1:ty),* $(,)?) -> $fn_ret_1:ty
            $fn_block_1:block

        unsafe fn cmd_set_dynamic($self_ref_2:tt $self_2:ident, $($arg_name_2:ident: $arg_ty_2:ty),*, $(,)?)
            $fn_block_2:block
    ) => {
        $(#[$meta])+
        /// # Default values
        $(
            #[doc = concat!(
                "[`",
                stringify!($field_name),
                "`][Self::",
                stringify!($field_name),
                "]: `",
                $field_default_str,
                "`",
            )]
        )*
        pub struct $name {$(
            $(#[doc = $field_doc])+
            pub $field_name: $field_ty,
        )+}

        impl $name {

            #[allow(unused)]
            const NAME: &'static str = stringify!($name);
        }

        impl Default for $name {

            fn default() -> Self {
                Self {$(
                    $field_name: $field_default,
                )+}
            }
        }

        impl PipelineStateObject for $name {

            const KIND: DynamicState = DynamicState::$name;

            fn check_validity($self_ref_1 $self_1, $($arg_name_1: $arg_ty_1),*) -> $fn_ret_1
                $fn_block_1

            unsafe fn cmd_set_dynamic($self_ref_2 $self_2, $($arg_name_2: $arg_ty_2),*)
                $fn_block_2
        }

        impl ToOwnedIn<AnyAllocator> for $name {

            type OwnedIn = Self;
            type Error = ();
    
            #[inline]
            fn to_owned_in(&self, _alloc: AnyAllocator) -> Result<Self::OwnedIn, Self::Error> {
                Ok(self.clone())
            }
        }
    };
}

macro_rules! enable_state {
    {
        $(#[doc = $doc:literal])+
        pub struct $name:ident {
            $(#[doc = $field_doc:literal])+
            pub enable: bool,
        }

        cmd = $($cmd:ident)? $([$($cmd_alt:tt)*])?
    } => {

        state! {
            $(#[doc = $doc])+
            #[repr(C)]
            #[derive(Clone, Copy, NoUninit, ByteHash, ByteEq)]
            pub struct $name {
                $(#[doc = $field_doc])+
                #[default(false, "false")]
                pub enable: bool,
            }

            fn check_validity(
                &self,
                _device: &Device,
                ctx: &mut PipelineStateContext,
            ) -> Result<(), Error> {
                if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                    Err(state_not_dynamic_err(Self::NAME))?
                }
                Ok(())
            }

            $(
                unsafe fn cmd_set_dynamic(
                    &self,
                    device: &Device,
                    command_buffer: &CommandBuffer,
                    _allocator: &dyn Allocator,
                )
                {
                    unsafe {
                        device.functions()
                            .$cmd(
                                command_buffer.handle(),
                                self.enable,
                            );
                    }
                }
            )?

            $(
                $($cmd_alt)*
            )?
        }
    };
}

fn state_not_dynamic_err(state: &str) -> Error {
    err!(
        "attempting to set the `{state}` state dynamically when it is not dynamic within the pipeline",
    )
}

/// Contains all available [`pipeline state objects`][PipelineStateObject].
pub mod pipeline_state {
    use super::*;

    use bitflags::Flags;

    use bytemuck::{NoUninit, ByteEq, ByteHash};

    use crate::mem::{iter::CollectIn, alloc_vec::FixedVec32};

    use tuhka::vk::{StencilFaceFlags, SampleCountFlags};

    state! {
        /// Specifies the width of rasterized line segments for a pipeline.
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteEq, ByteHash)]
        pub struct LineWidth {
            /// The width of rasterized line segments.
            ///
            /// # Valid usage
            /// If the [`wide_lines`][1] feature is not enabled, this **must** be set to `1.0`.
            ///
            /// [1]: vk_10::wide_lines
            #[default(1.0, "1.0")]
            pub line_width: f32,
        }


        fn check_validity(&self, device: &Device, ctx: &mut PipelineStateContext) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if self.line_width != 1.0 &&
                !device.is_feature_enabled(vk_10::wide_lines::NAME)
            {
                Err(err!(
                    "`line_width` is not `1.0` but the `vk_10::wide_lines` feature is not enabled"
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions().cmd_set_line_width(
                    command_buffer.handle(),
                    self.line_width
                );
            }
        }
    }
    state! {
        /// Specifies depth bias factors and clamp.
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteEq, ByteHash)]
        pub struct DepthBias {
            /// A scalar controlling the constant depth value added to each fragment.
            ///
            /// The default value is `0.0`.
            #[default(0.0, "0.0")]
            pub constant_factor: f32,
            /// The maximum (or minimum) depth bias of a fragemnt.
            ///
            /// The default value is `0.0`.
            ///
            /// # Valid usage
            /// If the [`depth_bias_clamp`][1] feature is not enabled, this **must** be set to
            /// `0.0`.
            ///
            /// [1]: vk_10::depth_bias_clamp
            #[default(0.0, "0.0")]
            pub clamp: f32,
            /// A scalar factor applied to a fragment's slope in depth bias calculations.
            #[default(0.0, "0.0")]
            pub slope_factor: f32,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if self.clamp != 0.0 &&
                !device.is_feature_enabled(vk_10::depth_bias_clamp::NAME)
            {
                Err(err!(
                    "`clamp` is not `0.0` and the `vk_10::depth_bias_clamp` feature is not enabled"
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions().cmd_set_depth_bias(
                    command_buffer.handle(),
                    self.constant_factor,
                    self.clamp,
                    self.slope_factor,
                );
            }
        }
    }
    state! {
        /// An array of four values used as the `R`, `G`, `B` and `A` components of the blend
        /// constant that are used in blending, depending on the [`blend factor`][BlendFactor].
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteEq, ByteHash)]
        pub struct BlendConstants {
            /// The blend constants.
            #[default([0.0; 4], "[0.0; 4]")]
            pub constants: [f32; 4],
        }


        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions().cmd_set_blend_constants(
                    command_buffer.handle(),
                    &self.constants,
                );
            }
        }
    }
    state! {
        /// Specifies the minimum and maximum depth bounds used in depth bounds tests.
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteEq, ByteHash)]
        pub struct DepthBounds {
            /// The minimum depth bound.
            #[default(0.0, "0.0")]
            pub min: f32,
            /// The maximum depth bound.
            #[default(1.0, "1.0")]
            pub max: f32,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if !matches!(self.min, 0.0..=1.0) {
                Err(err!(
                    "`min` depth bound `{}` is not in the range `0.0..=1.0",
                    self.min,
                ))?
            }
            if !matches!(self.max, 0.0..=1.0) {
                Err(err!(
                    "`max` depth bound `{}` is not in the range `0.0..=1.0",
                    self.max,
                ))?
            }
            if self.min > self.max {
                Err(err!(
                    "`min` depth bound `{}` is greater than `max` depth bound `{}`",
                    self.min, self.max,
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions().cmd_set_depth_bounds(
                    command_buffer.handle(),
                    self.min,
                    self.max,
                );
            }
        }
    }
    state! {
        /// Specifies stencil operation compare mask.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct StencilCompareMask {
            /// Specifies the compare mask of the front face.
            ///
            /// If this is set dynamically, a [`None`] value means that the compare mask is not
            /// updated for the front facing state. Otherwise this **must** be `Some`.
            #[default(Some(0), "Some(0)")]
            pub front: Option<u32>,
            /// Specifies the compare mask of the back face.
            ///
            /// If this is set dynamically, a [`None`] value means that the compare mask is not
            /// updated for the back facing state. Otherwise this **must** be `Some`.
            #[default(Some(0), "Some(0)")]
            pub back: Option<u32>,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            } else {
                if self.front.is_none() ||
                    self.back.is_none()
                {
                    Err(err!(
                        "`front` and `back` must be both specified in the initial pipeline state"
                    ))?
                }
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            if self.front == self.back &&
                let Some(mask) = self.front
            {
                unsafe {
                    device.functions().cmd_set_stencil_compare_mask(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT_AND_BACK,
                        mask,
                    );
                }
                return
            }
            if let Some(mask) = self.front {
                unsafe {
                    device.functions().cmd_set_stencil_compare_mask(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT,
                        mask,
                    );
                }
            }
            if let Some(mask) = self.back {
                unsafe {
                    device.functions().cmd_set_stencil_compare_mask(
                        command_buffer.handle(),
                        StencilFaceFlags::BACK,
                        mask,
                    );
                }
            }
        }
    }
    state! {
        /// Specifies stencil operation write mask.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct StencilWriteMask {
            /// Specifies the write mask of the front face.
            ///
            /// If this is set dynamically, a [`None`] value means that the write mask is not
            /// updated for the front facing state. Otherwise this **must** be `Some`.
            #[default(Some(0), "Some(0)")]
            pub front: Option<u32>,
            /// Specifies the write mask of the back face.
            ///
            /// If this is set dynamically, a [`None`] value means that the write mask is not
            /// updated for the back facing state. Otherwise this **must** be `Some`.
            #[default(Some(0), "Some(0)")]
            pub back: Option<u32>,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            } else {
                if self.front.is_none() ||
                    self.back.is_none()
                {
                    Err(err!(
                        "`front` and `back` must be both specified in the initial pipeline state"
                    ))?
                }
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            if self.front == self.back &&
                let Some(mask) = self.front
            {
                unsafe {
                    device.functions().cmd_set_stencil_write_mask(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT_AND_BACK,
                        mask,
                    );
                }
                return
            }
            if let Some(mask) = self.front {
                unsafe {
                    device.functions().cmd_set_stencil_write_mask(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT,
                        mask,
                    );
                }
            }
            if let Some(mask) = self.back {
                unsafe {
                    device.functions().cmd_set_stencil_write_mask(
                        command_buffer.handle(),
                        StencilFaceFlags::BACK,
                        mask,
                    );
                }
            }
        }
    }
    state! {
        /// Specifies stencil operation reference value that is used in unsigned stencil comparison.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct StencilReference {
            /// Specifies the reference of the front face.
            ///
            /// If this is set dynamically, a [`None`] value means that the reference is not
            /// updated for the front facing state. Otherwise this **must** be `Some`.
            #[default(Some(0), "Some(0)")]
            pub front: Option<u32>,
            /// Specifies the reference mask of the back face.
            ///
            /// If this is set dynamically, a [`None`] value means that the reference is not
            /// updated for the back facing state. Otherwise this **must** be `Some`.
            #[default(Some(0), "Some(0)")]
            pub back: Option<u32>,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            if self.front == self.back &&
                let Some(reference) = self.front
            {
                unsafe {
                    device.functions().cmd_set_stencil_reference(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT_AND_BACK,
                        reference,
                    );
                }
                return
            }
            if let Some(reference) = self.front {
                unsafe {
                    device.functions().cmd_set_stencil_reference(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT,
                        reference,
                    );
                }
            }
            if let Some(reference) = self.back {
                unsafe {
                    device.functions().cmd_set_stencil_reference(
                        command_buffer.handle(),
                        StencilFaceFlags::BACK,
                        reference,
                    );
                }
            }
        }
    }
    state! {
        /// Specifies pipeline triangle culling mode.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct CullMode {
            /// The [`CullMode`][crate::CullMode].
            #[default(crate::CullMode::empty(), "empty bitmask")]
            pub mode: crate::CullMode,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("CullMode"))?
            }
            let unknown_bits = self.mode.difference(crate::CullMode::all());
            if !unknown_bits.is_empty() {
                Err(err!("unknown cull mode bits `{unknown_bits:b}` detected"))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions()
                    .cmd_set_cull_mode(
                        command_buffer.handle(),
                        self.mode.into(),
                    );
            }
        }
    }
    state! {
        /// Specifies that front-facing orientation of a pipeline.
        #[derive(Clone, Copy)]
        pub struct FrontFace {
            /// The [`FrontFace`][crate::FrontFace] value.
            #[default(crate::FrontFace::Ccw, "FrontFace::Ccw")]
            pub front_face: crate::FrontFace,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("FrontFace"))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions()
                    .cmd_set_front_face(
                        command_buffer.handle(),
                        self.front_face.into(),
                    );
            }
        }
    }
    state! {
        /// Specifies the topology type of the pipeline's input assembly state.
        #[derive(Clone, Copy)]
        pub struct PrimitiveTopology {
            /// The [`PrimitiveTopology`][crate::PrimitiveTopology] value.
            #[default(crate::PrimitiveTopology::TriangleList, "PrimitiveTopology::TriangleList")]
            pub topology: crate::PrimitiveTopology,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("PrimitiveTopology"))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions()
                    .cmd_set_primitive_topology(
                        command_buffer.handle(),
                        self.topology.into(),
                    );
            }
        }
    }
    enable_state! {
        /// Specifies whether depth test is enabled.
        pub struct DepthTestEnable {
            /// Whether to enable depth testing.
            pub enable: bool,
        }
        cmd = cmd_set_depth_test_enable
    }
    enable_state! {
        /// Specifies whether depth writes are enabled.
        pub struct DepthWriteEnable {
            /// Whether to enable depth writes.
            pub enable: bool,
        }

        cmd = cmd_set_depth_write_enable
    }
    state! {
        /// Specifies depth comparison operator.
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteHash, ByteEq)]
        pub struct DepthCompareOp {
            /// The operator.
            #[default(CompareOp::Never, "CompareOp::Never")]
            pub op: CompareOp,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions()
                    .cmd_set_depth_compare_op(
                        command_buffer.handle(),
                        self.op.into(),
                    );
            }
        }
    }
    enable_state! {
        /// Specifies whether depth bounds test is enabled.
        pub struct DepthBoundsTestEnable {
            /// Whether to enable depth bounds test.
            pub enable: bool,
        }

        cmd = cmd_set_depth_bounds_test_enable
    }
    enable_state! {
        /// Specifies whether stencil test is enabled.
        pub struct StencilTestEnable {
            /// Whether to enable stencil test.
            pub enable: bool,
        }

        cmd = cmd_set_stencil_test_enable
    }
    state! {
        /// Specifies stencil operation.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct StencilOp {
            /// Specifies the stencil operations of the front face.
            ///
            /// If this is set dynamically, a [`None`] value means that the operations are not
            /// updated for the front facing state. Otherwise this **must** be `Some`
            #[default(Some(default()), "Some(Default::default())")]
            pub front: Option<StencilOpState>,
            /// Specifies the stencil operations of the back face.
            ///
            /// If this is set dynamically, a [`None`] value means that the operations are not
            /// updated for the back facing state. Otherwise this **must** be `Some`.
            #[default(Some(default()), "Some(Default::default())")]
            pub back: Option<StencilOpState>,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if let Some(ctx) = ctx.inner().get_dynamic() {
                if !ctx.is_state_dynamic(Self::KIND) {
                    Err(state_not_dynamic_err(Self::NAME))?
                }
            } else {
                if self.front.is_none() ||
                    self.back.is_none()
                {
                    Err(err!(
                        "`front` and `back` must be both specified in the initial pipeline state"
                    ))?
                }
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            if self.front == self.back &&
                let Some(op) = self.front
            {
                unsafe {
                    device.functions().cmd_set_stencil_op(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT_AND_BACK,
                        op.fail_op.into(),
                        op.pass_op.into(),
                        op.depth_fail_op.into(),
                        op.compare_op.into(),
                    );
                }
                return
            }
            if let Some(op) = self.front {
                unsafe {
                    device.functions().cmd_set_stencil_op(
                        command_buffer.handle(),
                        StencilFaceFlags::FRONT,
                        op.fail_op.into(),
                        op.pass_op.into(),
                        op.depth_fail_op.into(),
                        op.compare_op.into(),
                    );
                }
            }
            if let Some(op) = self.back {
                unsafe {
                    device.functions().cmd_set_stencil_op(
                        command_buffer.handle(),
                        StencilFaceFlags::BACK,
                        op.fail_op.into(),
                        op.pass_op.into(),
                        op.depth_fail_op.into(),
                        op.compare_op.into(),
                    );
                }
            }
        }
    }
    enable_state! {
        /// Specifies primitives are discarded before the rasterization stage.
        pub struct RasterizerDiscardEnable {
            /// Whether to enable rasterizer discard.
            pub enable: bool,
        }

        cmd = cmd_set_rasterizer_discard_enable
    }
    enable_state! {
        /// Specifies to bias fragment depth values.
        pub struct DepthBiasEnable {
            /// Whether to enable depth bias.
            pub enable: bool,
        }

        cmd = cmd_set_depth_bias_enable
    }
    enable_state! {
        /// Specifies whether a special vertex index value is treated as restarting the assembly of primitive.
        pub struct PrimitiveRestartEnable {
            /// Whether to enable primitive restart.
            pub enable: bool,
        }

        cmd = cmd_set_primitive_restart_enable
    }
    state! {

        /// Specifies line stipple options.
        #[repr(C)]
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct LineStipple {
            /// The repeat factor used in stippled line rasterization.
            ///
            /// # Valid usage
            /// This must be in the range `1..256`
            #[default(1, "1")]
            pub factor: u32,
            /// The bit pattern used in stippled line rasterization.
            #[default(0, "0")]
            pub pattern: u16,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if !matches!(self.factor, 1..256) {
                Err(err!(
                    "`LineStipple` `factor` is not in the range `1..256`"
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            unsafe {
                device.functions()
                    .cmd_set_line_stipple(
                    command_buffer.handle(),
                    self.factor,
                    self.pattern
                );
            }
        }
    }
    state! {

        /// Specifies the vertex input state of a pipeline.
        #[derive(Clone, PartialEq, Eq, Hash)]
        pub struct VertexInput {
            /// A set of vertex input bindings specifying unique bindings with unique binding
            /// numbers used by [`attributes`][Self::attributes].
            ///
            /// # Valid usage
            /// - Each binding number **must** be unique within the set of bindings.
            #[default(Sorted::new(), "empty set")]
            pub bindings: Sorted<VertexInputBindingDescription>,
            /// A set of vertex input attributes mapping shader input variable locations to
            /// [`bindings`][Self::bindings] and defining the memory layout of those locations.
            ///
            /// # Valid usage
            /// - Each binding number in this set **must** be included in
            ///   [`bindings`][Self::bindings].
            /// - Each `location` in this set **must** be unique.
            #[default(Sorted::new(), "empty set")]
            pub attributes: Sorted<VertexInputAttributeDescription>,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            let mut zero_divisor = false;
            let mut any_input_rate_divisor = self.bindings
                .first()
                .is_some_and(|b| { zero_divisor = b.divisor == 0; b.divisor != 1});
            let max_stride = device
                .gpu_info()
                .limits.max_vertex_input_binding_stride();
            let max_bindings = device
                .gpu_info()
                .limits.max_vertex_input_bindings();
            let max_attributes = device
                .gpu_info()
                .limits.max_vertex_input_attributes();
            let max_offset = device
                .gpu_info()
                .limits.max_vertex_input_attribute_offset();
            for i in 0..self.bindings.len().saturating_sub(1) as usize {
                let binding = self.bindings[i + 1];
                zero_divisor |= binding.divisor == 0;
                any_input_rate_divisor |= binding.divisor != 1;
                if self.bindings[i].binding == binding.binding {
                    Err(err!(
                        "binding `{}` is repeated", self.bindings[i].binding
                    ))?
                }
                if binding.stride > max_stride {
                    Err(err!(
                        "the `stride` member `{}` of binding `{}` is greater than the maxmimum allowed stride `{max_stride}`",
                        binding.stride,
                        binding.binding,
                    ))?
                }
                if binding.binding > max_bindings {
                    Err(err!(
                        "the binding number `{}` is greater than the maximum allowed binding count `{max_bindings}`",
                        binding.binding,
                    ))?
                }
            }
            if zero_divisor
                && device.is_feature_enabled(vk_14::vertex_attribute_instance_rate_zero_divisor::NAME) {
                Err(err!(
                    "a `divisor` in vertex bindings is zero, but the {}",
                    "`vk_14::vertex_attribute_instance_rate_zero_divisor` feature is not enabled"
                ))?
            }
            if let Some(attr) = self.attributes.first() &&
                !self.bindings.iter().any(|b| attr.binding == b.binding)
            {
                Err(err!(
                    "attribute with location `{}` references an undefined binding `{}`",
                    attr.location, attr.binding
                ))?
            }
            for i in 0..self.attributes.len().saturating_sub(1) as usize {
                let attr = self.attributes[i + 1];
                if self.attributes[i].location == attr.location {
                    Err(err!(
                        "location `{}` is repeated", self.attributes[i].location,
                    ))?
                }
                if !self.bindings.iter().any(|b| b.binding == attr.binding) {
                    Err(err!(
                        "attribute with location `{}` references an undefined binding `{}`",
                        attr.location, attr.binding
                    ))?
                }
                if attr.location > max_attributes {
                    Err(err!(
                        "the location `{}` is greater than the maximum allowed vertex input attributes `{max_attributes}`",
                        attr.location,
                    ))?
                }
                if attr.offset > max_offset {
                    Err(err!(
                        "the offset `{}` of attribute with location `{}` is greater than the maximum allowed offset `{}`",
                        attr.offset, attr.location, max_offset,
                    ))?
                }
                if !device
                    .query_format_features_buffer(attr.format)
                    .contains(FormatFeatures::VERTEX_BUFFER)
                {
                    Err(err!(
                        "the format `{}` of attribute at location `{}` cannot be used as a vertex attribute format",
                        attr.format,
                        attr.location,
                    ))?
                }
            }
            if self.bindings.len() > device.gpu_info().limits.max_vertex_input_bindings() {
                Err(err!(
                    "number of bindings `{}` is greater than `max_vertex_input_bindings` `{}`",
                    self.bindings.len(), device.gpu_info().limits.max_vertex_input_bindings(),
                ))?
            }
            if self.attributes.len() > device.gpu_info().limits.max_vertex_input_attributes() {
                Err(err!(
                    "number of attributes `{}` is greater than `max_vertex_input_bindings` `{}`",
                    self.attributes.len(), device.gpu_info().limits.max_vertex_input_attributes(),
                ))?
            }
            ctx.deny_non_zero_first_instance = any_input_rate_divisor;
            for location in ctx.vertex_input_variables
                .iter()
                .copied()
                .flatten()
            {
                if !self.attributes.iter().any(|attr| attr.location == location) {
                    Err(err!(
                        "`attributes` doesn't contain location `{location}`, but the vertex shader contains that input location",
                    ))?
                }
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            allocator: &dyn Allocator,
        ) {
            use tuhka::vk;
            let feature = device
                .get_feature(vk_ext::vertex_input_dynamic_state::NAME)
                .unwrap();
            let mut bindings = FixedVec32::with_capacity_in(
                self.bindings.len(),
                allocator,
            ).expect("allocation failed");
            let mut attributes = FixedVec32::with_capacity_in(
                self.attributes.len(),
                allocator,
            ).expect("allocation failed");
            bindings.extend(self.bindings.iter().map(|binding| vk::VertexInputBindingDescription2EXT
                ::default()
                .binding(binding.binding)
                .stride(binding.stride)
                .input_rate(binding.input_rate.into())
                .divisor(binding.divisor)
            ));
            attributes.extend(self.attributes.iter().map(|attr| vk::VertexInputAttributeDescription2EXT
                ::default()
                .location(attr.location)
                .binding(attr.binding)
                .format(attr.format.into())
                .offset(attr.offset)
            ));
            unsafe {
                feature.get(device)
                    .cmd_set_vertex_input(
                        command_buffer.handle(),
                        &bindings,
                        &attributes
                    );
            }
        }
    }
    /*
    state! {

        /// Specifies the number of control points per tessellation patch.
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteEq, ByteHash)]
        pub struct PatchControlPoints {
            /// The number of control points per patch.
            ///
            /// This **must** be less than or equal to [`max_tessellation_patch_size`][1].
            ///
            /// [1]: GpuLimits::max_tessellation_patch_size
            #[default(NonZeroU32::ONE, "1")]
            pub num_points: NonZeroU32,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if self.num_points.get() > device.gpu_info().limits.max_tessellation_patch_size() {
                Err(err!(
                    "the number of patch control points `{}` is greater than the maximum `{}`",
                    self.num_points, device.gpu_info().limits.max_tessellation_patch_size()
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state2_patch_control_points::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_patch_control_points(
                        command_buffer.handle(),
                        self.num_points.get()
                    );
            }
        }
    }*/
    state! {
        /// Specifies a logical operation used for integer blending.
        #[derive(Clone, Copy)]
        pub struct LogicOp {
            /// The [`LogicOp`][crate::LogicOp] value.
            #[default(crate::LogicOp::Clear, "LogicOp::Clear")]
            pub op: crate::LogicOp,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("LogicOp"))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state2_logic_op::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_logic_op(
                        command_buffer.handle(),
                        self.op.into()
                    );
            }
        }
    }
    /*
    pub use crate::TessellationDomainOrigin;
    impl PipelineStateObject for TessellationDomainOrigin {

        const KIND: DynamicState = DynamicState::TessellationDomainOrigin;

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error>
        {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("TessellationDomainOrigin"))?
            }
            Ok(())
        }
        
        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_tessellation_doman_origin::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_tessellation_domain_origin(
                        command_buffer.handle(),
                        (*self).into()
                    );
            }
        }
    }*/
    state! {
        /// Specifies whether depth clamping is enabled.
        #[derive(Clone, Copy)]
        pub struct DepthClampEnable {
            /// Whether to enable depth clamping.
            ///
            /// If the [`depth_clamp`][1] feature is not enabled, this **must** be `false`.
            ///
            /// [1]: vk_10::depth_clamp
            #[default(false, "false")]
            pub enable: bool,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if self.enable &&
                !device.is_feature_enabled(vk_10::depth_clamp::NAME)
            {
                Err(err!(
                    "`DepthClampEnable` is `true`, but the `vk_10::depth_clamp` feature is not enabled"
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_depth_clamp_enable::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_depth_clamp_enable(
                        command_buffer.handle(),
                        self.enable
                    );
            }
        }
    }
    state! {
    
        /// Specifies polygon rasterization mode of a pipeline.
        #[derive(Clone, Copy)]
        pub struct PolygonMode {
            /// The [`PolygonMode`][crate::PolygonMode] value.
            ///
            /// # Valid usage
            /// - if the [`vk_10::fill_mode_non_solid`] feature is not enabled, this **must** be
            ///  [`Fill`][crate::PolygonMode::Fill].
            #[default(crate::PolygonMode::Fill, "PolygonMode::Fill")]
            pub mode: crate::PolygonMode,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("PolygonMode"))?
            }
            if self.mode != crate::PolygonMode::Fill
                && !device.is_feature_enabled(vk_10::fill_mode_non_solid::NAME)
            {
                Err(err!(
                    "`vk_10::fill_mode_non_solid` is not enabled, but polygon mode is `{:?}`",
                    self.mode,
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_polygon_mode::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_polygon_mode(
                        command_buffer.handle(),
                        self.mode.into()
                    );
            }
        }
    }
    state! {
        /// Specifies number of samples used in rasterization.
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteEq, ByteHash)]
        pub struct RasterizationSamples {
            /// The number of samples.
            #[default(SampleCountBit::X1, "SampleCountBit::X1")]
            pub sample_count: SampleCountBit,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_rasterization_samples::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_rasterization_samples(
                        command_buffer.handle(),
                        self.sample_count.into()
                    );
            }
        }
    }
    state! {
        /// Specifies a sample mask, which is compared against the [coverage mask][1] in
        /// multisample rendering.
        ///
        /// If the bit associated with a sample index `i` is set to `0`, the coverage mask bit for `i` is also
        /// set to `0`.
        ///
        /// The sample index `i` associated with a sample mask bit is given by the formula
        /// `i = 32 * w + b` where `w` is an array index into the mask and `b` is the bit number of
        /// the element at index `w`.
        ///
        /// Setting [`mask`][2] to `None` is equivalent to setting the mask to `[u32::MAX; 2]`
        /// (all bits set).
        ///
        /// [1]: https://docs.vulkan.org/spec/latest/chapters/primsrast.html#primsrast-multisampling-coverage-mask
        /// [2]: Self::mask
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct SampleMask {
            /// alksdjkal
            #[default(None, "None")]
            pub mask: Option<[u32; 2]>,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_sample_mask::NAME)
                .unwrap();
            unsafe {
                let mask = self.mask.unwrap_or([u32::MAX; 2]);
                feature.get(device)
                    .cmd_set_sample_mask(
                        command_buffer.handle(),
                        SampleCountFlags::TYPE_64,
                        Some(&mask),
                    );
            }
        }
    }
    state! {
        /// Controls whether a temporary coverage value is generated based on the alpha component of a
        /// fragment’s first color output in multisample rendering.
        ///
        /// This is described in detail in the [`multisample coverage section`][1] of the Vulkan docs.
        ///
        /// [1]: https://docs.vulkan.org/spec/latest/chapters/fragops.html#fragops-covg
        #[derive(Clone, Copy)]
        pub struct AlphaToCoverageEnable {
            /// Whether to enable alpha to coverage.
            #[default(false, "false")]
            pub enable: bool,
        }

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_alpha_to_coverage_enable::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_alpha_to_coverage_enable(
                        command_buffer.handle(),
                        self.enable
                    );
            }
        }
    }
    state! {
        /// Controls whether the alpha component of a fragment’s first color output is replaced
        /// with one in multisample rendering.
        ///
        /// This is described in detail in the [`multisample coverage section`][1] of the Vulkan docs.
        ///
        /// [1]: https://docs.vulkan.org/spec/latest/chapters/fragops.html#fragops-covg
        #[derive(Clone, Copy)]
        pub struct AlphaToOneEnable {
            /// Whether to enable alpha to coverage.
            ///
            /// If the [`alpha_to_one`][1] feature is not enabled, this **must** be `false`.
            ///
            /// [1]: vk_10::alpha_to_one
            #[default(false, "false")]
            pub enable: bool,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if self.enable &&
                !device.is_feature_enabled(vk_10::alpha_to_one::NAME)
            {
                Err(err!(
                    "`AlphaToOneEnable` is `true` but the `vk_10::alpha_to_one` feature is not enabled."
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_alpha_to_one_enable::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_alpha_to_one_enable(
                        command_buffer.handle(),
                        self.enable
                    );
            }
        }
    }
    state! {
        /// Specifies whether to apply logical operations instead of regular blending in rendering.
        ///
        /// If this is enabled, [`LogicOp`] specifies an operation between a fragment's color value
        /// and the existing value in the color attachment.
        #[derive(Clone, Copy)]
        pub struct LogicOpEnable {
            /// Whether to enable logical operations.
            ///
            /// If the [`logic_op`][1] feature is not enabled, this **must** be set to `false`.
            ///
            /// [1]: vk_10::logic_op
            #[default(false, "false")]
            pub enable: bool,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err(Self::NAME))?
            }
            if self.enable &&
                !device.is_feature_enabled(vk_10::logic_op::NAME)
            {
                Err(err!(
                    "`LogicOpEnable` is `true` but the `vk_10::logic_op` feature is not enabled."
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_logic_op_enable::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_logic_op_enable(
                        command_buffer.handle(),
                        self.enable
                    );
            }
        }
    }
    /// Specifies whether to enable color blending for each color attachment.
    #[derive(Default, Clone)]
    pub struct ColorBlendEnable<'a> {
        /// Whether to enable color blending per color attachment.
        ///
        /// # Valid usage
        /// - The number of elements in this slice **must** be equal to the number of color
        ///   attachments in the pipeline 
        pub enables: CowIn<'a, [bool], AnyAllocator>,
    }
    impl<'a> ColorBlendEnable<'a> {
        /// Creates this state.
        /// 
        /// # Valid usage
        /// - The number of elements in the slice **must** be equal to the number of color
        ///   attachments in the pipeline 
        #[inline]
        pub fn new(enables: &'a [bool]) -> Self {
            Self { enables: CowIn::Borrowed(enables) }
        }

        #[inline]
        pub(crate) fn into_static(
            self,
            alloc: AnyAllocator,
        ) -> Result<ColorBlendEnable<'static>, <[bool] as ToOwnedIn<AnyAllocator>>::Error> {
            Ok(ColorBlendEnable {
                enables: self.enables.into_static(alloc)?,
            })
        }
    }
    impl PipelineStateObject for ColorBlendEnable<'_> {

        const KIND: DynamicState = DynamicState::ColorBlendEnable;

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("ColorBlendEnable"))?
            }
            if self.enables.len() as u32 != ctx.color_attachment_count
            {
                Err(err!(
                    "`ColorBlendEnable` number of values `{}` is not equal to the number of attachments `{}`",
                    self.enables.len(), ctx.color_attachment_count,
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_color_blend_enable::NAME)
                .unwrap();
            let values: FixedVec32<_, _> = self
                .enables
                .iter()
                .map(|&v| v as u32)
                .collect_in(allocator)
                .expect("allocation failed");
            unsafe {
                feature.get(device)
                    .cmd_set_color_blend_enable(
                        command_buffer.handle(),
                        0,
                        &values,
                    );
            }
        }
    }
    /// Specifies attachment color blend equations for a pipeline.
    #[derive(Default, Clone)]
    pub struct ColorBlendEquation<'a> {
        /// The equations per color attachment.
        ///
        /// # Valid usage
        /// - The number of elements in this slice **must** be equal to the number of color
        ///   attachments in the pipeline 
        pub equations: CowIn<'a, [crate::ColorBlendEquation], AnyAllocator>
    }
    impl<'a> ColorBlendEquation<'a> {
        /// Creates this state.
        /// 
        /// # Valid usage
        /// - The number of elements in the slice **must** be equal to the number of color
        ///   attachments in the pipeline 
        #[inline]
        pub fn new(equations: &'a [crate::ColorBlendEquation]) -> Self {
            Self { equations: CowIn::Borrowed(equations) }
        }

        #[inline]
        pub(crate) fn into_static(self, alloc: AnyAllocator) -> Result<
            ColorBlendEquation<'static>,
            <[crate::ColorBlendEquation] as ToOwnedIn<AnyAllocator>>::Error
        > {
            Ok(ColorBlendEquation {
                equations: self.equations.into_static(alloc)?,
            })
        }
    }
    impl PipelineStateObject for ColorBlendEquation<'_> {

        const KIND: DynamicState = DynamicState::ColorBlendEquation;

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error>
        {
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("ColorBlendEquation"))?
            }
            if self.equations.len() as u32 != ctx.color_attachment_count
            {
                Err(err!(
                    "`ColorBlendEquation` number of values `{}` is not equal to pipeline color attachment count `{}`",
                    self.equations.len(), ctx.color_attachment_count,
                ))?
            }
            if self.equations.iter().any(|eq| eq.uses_second_source()) 
            {
                if !device.is_feature_enabled(vk_10::dual_src_blend::NAME)
                {
                    Err(err!("`ColorBlendEquation` uses dual source blending, but the `vk_10::dual_src_blend` feature is not enabled"))?
                }
                if ctx.color_attachment_count > device.gpu_info().limits.max_fragment_dual_src_attachments() {
                    Err(err!(
                        "`ColorBlendEquation` uses dual source blending and color attachment count `{}` {} `{}`",
                        self.equations.len(),
                        "is greater than `max_fragment_dual_src_attachments`",
                        device.gpu_info().limits.max_fragment_dual_src_attachments(),
                    ))?
                } 
            }
            Ok(())
        }
        
        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            use tuhka::vk::ColorBlendEquationEXT;
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_color_blend_equation::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_color_blend_equation(
                        command_buffer.handle(),
                        0,
                        bytemuck::cast_slice::<crate::ColorBlendEquation, ColorBlendEquationEXT>(&self.equations)
                    );
            }
        }
    }
    /// Specifies which color components are enabled for writing per attachment.
    #[derive(Default, Clone)]
    pub struct ColorWriteMask<'a> {
        /// The [`ColorComponents`] of each attachment
        ///
        /// # Valid usage
        /// - The number of elements in this slice **must** be equal to the number of color
        ///   attachments in the pipeline 
        pub components: CowIn<'a, [ColorComponents], AnyAllocator>,
    }
    impl<'a> ColorWriteMask<'a> {
        /// Creates this state.
        /// 
        /// # Valid usage
        /// - The number of elements in the slice **must** be equal to the number of color
        ///   attachments in the pipeline.
        #[inline]
        pub fn new(components: &'a [ColorComponents]) -> Self {
            Self { components: CowIn::Borrowed(components) }
        }

        #[inline]
        pub(crate) fn into_static(self, alloc: AnyAllocator) -> Result<
            ColorWriteMask<'static>,
            <[crate::ColorComponents] as ToOwnedIn<AnyAllocator>>::Error
        > {
            Ok(ColorWriteMask {
                components: self.components.into_static(alloc)?,
            })
        }
    }
    impl PipelineStateObject for ColorWriteMask<'_> {

        const KIND: DynamicState = DynamicState::ColorWriteMask;

        fn check_validity(
            &self,
            _device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error>
        {   
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("ColorWriteMask"))?
            }
            if self.components.len() != ctx.color_attachment_count as usize {
                Err(err!(
                    "`ColorWriteMask` number of values `{}` is not equal to pipeline color attachment count `{}`",
                    self.components.len(), ctx.color_attachment_count,
                ))?
            }
            if let Some((i, bits)) = self.components.iter().enumerate().find(|(_, mask)| mask.contains_unknown_bits()) {
                Err(err!(
                    "color attachment write mask at index `{i}` contains unknown bits {}",
                    bits.difference(ColorComponents::all()),
                ))?
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            use tuhka::vk::ColorComponentFlags;
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_color_write_mask::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_color_write_mask(
                        command_buffer.handle(),
                        0,
                        bytemuck::cast_slice::<ColorComponents, ColorComponentFlags>(&self.components)
                    );
            }
        }
    }
    state! {
        /// Specifies line rasterization mode of a pipeline.
        #[derive(Clone, Copy)]
        pub struct LineRasterizationMode {
            /// The [`LineRasterizationMode`][crate::LineRasterizationMode] value.
            #[default(crate::LineRasterizationMode::Default, "LineRasterizationMode::Default")]
            pub mode: crate::LineRasterizationMode,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error> {
            use crate::LineRasterizationMode as M;
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("LineRasterizationMode"))?
            }
            if ctx.stippled_lines {
                match self.mode {
                    M::Default => {},
                    M::Rectangular => if !device.is_feature_enabled(vk_14::stippled_rectangular_lines::NAME) {
                        Err(err!(
                            "line-stipple is enabled and rasterization mode is `Rectangular`, but the {}",
                            "`vk_14::stippled_rectangular_lines` feature is not enabled",
                        ))?
                    },
                    M::Bresenham => if !device.is_feature_enabled(vk_14::stippled_bresenham_lines::NAME) {
                        Err(err!(
                            "line-stipple is enabled and rasterization mode is `Bresenham`, but the {}",
                            "`vk_14::stippled_bresenham_lines` feature is not enabled",
                        ))?
                    },
                    M::RectangularSmooth => if !device.is_feature_enabled(vk_14::stippled_smooth_lines::NAME) {
                        Err(err!(
                            "line-stipple is enabled and rasterization mode is `RectangularSmooth`, but the {}",
                            "`vk_14::stippled_smooth_lines` feature is not enabled",
                        ))?
                    }
                }
            } else {
                match self.mode {
                    M::Default => {},
                    M::Rectangular => if !device.is_feature_enabled(vk_14::rectangular_lines::NAME) {
                        Err(err!(
                            "rasterization mode is `Rectangular`, but the `vk_14::rectangular_lines` feature is not enabled",
                        ))?
                    },
                    M::Bresenham => if !device.is_feature_enabled(vk_14::bresenham_lines::NAME) {
                        Err(err!(
                            "rasterization mode is `Bresenham`, but the `vk_14::bresenham_lines` feature is not enabled",
                        ))?
                    },
                    M::RectangularSmooth => if !device.is_feature_enabled(vk_14::smooth_lines::NAME) {
                        Err(err!(
                            "rasterization mode is `RectangularSmooth`, but the `vk_14::smooth_lines` feature is not enabled",
                        ))?
                    }
                }
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        ) {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_line_rasterization_mode::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_line_rasterization_mode(
                        command_buffer.handle(),
                        self.mode.into()
                    );
            }
        }
    }
    state! {
        /// Specifies whether stippled line rasterization is enabled.
        ///
        /// # Default values
        /// - [`enable`][Self::enable]: `false`
        #[repr(C)]
        #[derive(Clone, Copy, NoUninit, ByteHash, ByteEq)]
        pub struct LineStippleEnable {
            /// Whether to enable stippled line rasterization.
            ///
            /// # Valid usage
            /// If this is `true`, and if the current line rasterization mode is:
            /// - [`Rectangular`] the [`vk_14::stippled_rectangular_lines`] feature **must** be
            ///   enabled, or if its
            /// - [`Bresenham`] the [`vk_14::stippled_bresenham_lines`] feature **must** be
            ///   enabled, or if it is
            /// - [`RectangularSmooth`] the [`vk_14::stippled_smooth_lines`] feature **must** be
            ///   enabled.
            #[default(false, "false")]
            pub enable: bool,
        }

        fn check_validity(
            &self,
            device: &Device,
            ctx: &mut PipelineStateContext,
        ) -> Result<(), Error>
        {
            use crate::LineRasterizationMode as M;
            if ctx.inner().is_dynamic_and(|d| !d.is_state_dynamic(Self::KIND)) {
                Err(state_not_dynamic_err("LineStippleEnable"))?
            }
            if self.enable {
                match ctx.line_rasterization_mode {
                    M::Default => {},
                    M::Rectangular => if !device.is_feature_enabled(vk_14::stippled_rectangular_lines::NAME) {
                        Err(err!(
                            "line-stipple is enabled and rasterization mode is `Rectangular`, but the {}",
                            "`vk_14::stippled_rectangular_lines` feature is not enabled",
                        ))?
                    },
                    M::Bresenham => if !device.is_feature_enabled(vk_14::stippled_bresenham_lines::NAME) {
                        Err(err!(
                            "line-stipple is enabled and rasterization mode is `Bresenham`, but the {}",
                            "`vk_14::stippled_bresenham_lines` feature is not enabled",
                        ))?
                    },
                    M::RectangularSmooth => if !device.is_feature_enabled(vk_14::stippled_smooth_lines::NAME) {
                        Err(err!(
                            "line-stipple is enabled and rasterization mode is `RectangularSmooth`, but the {}",
                            "`vk_14::stippled_smooth_lines` feature is not enabled",
                        ))?
                    }
                }
            }
            Ok(())
        }

        unsafe fn cmd_set_dynamic(
            &self,
            device: &Device,
            command_buffer: &CommandBuffer,
            _allocator: &dyn Allocator,
        )
        {
            let feature = device
                .get_feature(vk_ext::extended_dynamic_state3_line_stipple_enable::NAME)
                .unwrap();
            unsafe {
                feature.get(device)
                    .cmd_set_line_stipple_enable(
                        command_buffer.handle(),
                        self.enable,
                    );
            }
        }
    }
}
