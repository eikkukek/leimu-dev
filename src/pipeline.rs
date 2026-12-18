mod cache;
mod state;
mod vertex;
mod mesh;
mod compute;

use core::num::NonZeroU32;

use crate::*;

pub use cache::*;
pub use state::*;
pub use vertex::*;
pub use mesh::*;
pub use compute::*;

/// Specifies the formats of attachments for a graphics pipeline.
#[derive(Default, Clone, Copy)]
pub struct PipelineAttachmentFormats<'a> {
    /// A bitmask of indices specifying which color attachments are active during rendering.
    ///
    /// If this is not `Some`, the [`layers`] attribute of [`RenderPassAttributes`] **must** be
    /// [`RenderLayers::Mask`] with an identical bitmask when rendering using this pipeline.
    ///
    /// [`layers`]: RenderPassAttributes::layers
    pub view_mask: Option<NonZeroU32>,
    /// Specifies the formats of color attachments in the pipeline.
    pub color: &'a [Format],
    /// Specifies the format of the depth attachment in the pipeline.
    ///
    /// [`Format::Undefined`] indicates that the attachment is unused.
    pub depth: Format,
    /// Specifies the format of the stencil attachment in the pipeline.
    ///
    /// [`Format::Undefined`] indicates that the attachment is unused.
    pub stencil: Format,
}

/// Contains the [`DynamicState`] of a pipeline.
#[derive(Clone)]
pub struct PipelineDynamicStates {
    state: HashSet<DynamicState>,
}

impl PipelineDynamicStates {

    /// Returns whether `state` is dynamic in the pipeline.
    #[inline]
    pub fn has_state(&self, state: DynamicState) -> bool {
        self.state.contains(&state)
    }
}

impl FromIterator<DynamicState> for PipelineDynamicStates {
    #[inline]
    fn from_iter<I: IntoIterator<Item = DynamicState>>(iter: I) -> Self {
        Self { state: HashSet::from_iter(iter) }
    }
}

/// Specifies shader sugroup size control for a pipeline.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum ShaderSubgroupSizeControl {
    /// Specifies that the subgroup size **may** vary in the shader stage.
    Varying,
    /// Specifies a required subgroup size for a shader stage.
    ///
    /// # Valid usage
    /// - The stage of the shader **must** be contained in [`required_subgroup_size_stages`].
    ///
    /// [`required_subgroup_size_stages`]:
    /// vk_13::subgroup_size_control::Properties::required_subgroup_size_stages
    Required {
        /// The size of the subgroup in the stage.
        ///
        /// # Valid usage
        /// - This **must** be in the range [`min_subgroup_size`]..=[`max_subgroup_size`].
        ///
        /// [`min_subgroup_size`]: vk_13::subgroup_size_control::Properties::min_subgroup_size
        /// [`max_subgroup_size`]: vk_13::subgroup_size_control::Properties::max_subgroup_size
        subgroup_size: u32,
    },
}

/// Additional attributes for a shader stage in a pipeline.
#[derive(Default, Clone)]
pub struct ShaderStagePipelineAttributes {
    /// Specifies an optional [`ShaderSubgroupSizeControl`] value controlling subgroup size in the
    /// shader stage.
    ///
    /// # Valid usage
    /// - If this is `Some`:
    ///     - the [`vk_13::subgroup_size_control`] feature **must** be enabled.
    ///
    /// [`vk_13::subgroup_size_control`]: vk_13::subgroup_size_control
    pub subgroup_size_control: Option<ShaderSubgroupSizeControl>,
    #[doc(hidden)]
    pub _non_exhaustive: (),
}

macro_rules! make_state {
    (
        $(#[$state_meta:meta])*
        pub struct $name:ident<'a> {$(
            $($field:ident: $state:ident)?
            $([$single_field:ident: $single_field_state:ident => $single_field_name:ident: $single_field_ty:ty])?
            $(<$new_field:ident: $new_field_state:ident$(<$new_lt:lifetime, $new_static_lt:lifetime>)? => $new_field_name:ident: $new_field_ty:ty>)?
            ,
        )*}

        $(#[$owned_meta:meta])*
        pub struct $owned:ident { ... }
    ) => {

        $(#[$state_meta])*
        pub struct $name<'a> {$(
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($state)]
            #[doc = r"` state and whether this state is dynamic."]
            pub $field: (pipeline_state::$state, bool),
            )?
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($bool_state)]
            #[doc = r"` state and whether this state is dynamic."]
            pub $single_field: (pipeline_state::$single_field_state, bool),
            )?
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($new_state)]
            #[doc = r"` state and whether this state is dynamic."]
            pub $new_field: (pipeline_state::$new_field_state $(<$new_lt>)?, bool),
            )?
        )*}

        impl<'a> $name<'a> {$(
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($state)]
            #[doc = r"` state."]
            pub fn $field(mut self, state: pipeline_state::$state, is_dynamic: bool) -> Self {
                self.$field = (state, is_dynamic);
                self
            })?
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($single_field_state)]
            #[doc = r"` state."]
            pub fn $single_field(mut self, $single_field_name: $single_field_ty, is_dynamic: bool) -> Self {
                self.$single_field = (pipeline_state::$single_field_state { $single_field_name }, is_dynamic);
                self
            })?
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($new_field_state)]
            #[doc = r"` state."]
            pub fn $new_field(mut self, $new_field_name: $new_field_ty, is_dynamic: bool) -> Self {
                self.$new_field = (pipeline_state::$new_field_state::new($new_field_name), is_dynamic);
                self
            })?
        )*}

        $(#[$owned_meta])*
        pub struct $owned {$(
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($state)]
            #[doc = r"` state."]           
            pub $field: pipeline_state::$state,
            )?
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($single_field_state)]
            #[doc = r"` state."]           
            pub $single_field: pipeline_state::$single_field_state,
            )?
            $(
            #[doc = r"Specifies the `"]
            #[doc = stringify!($new_field_state)]
            #[doc = r"` state."]           
            pub $new_field: pipeline_state::$new_field_state<'static>,
            )?
        )*}

        impl $owned {

            #[doc = r"Creates this state from [`"] 
            #[doc = stringify!($name)]
            #[doc = r"`]."] 
            pub fn new(
                initial: $name<'_>,
                alloc: AnyAllocator,
            ) -> Result<Self, mem::iter::FromIteratorInError> {
                Ok(Self {$(
                    $(
                    $field: initial.$field.0,
                    )?
                    $(
                    $single_field: initial.$single_field.0,
                    )?
                    $(
                    $new_field: initial.$new_field.0
                    $(.into_static(alloc.clone())? as pipeline_state::$new_field_state<$new_static_lt>)?,
                    )?
                )*})
            }

            pub(crate) unsafe fn cmd_set_initial(
                &self,
                command_buffer: &CommandBuffer,
                dynamic_states: &PipelineDynamicStates,
                alloc: &dyn Allocator,
            ) {
                let device = command_buffer
                    .pool()
                    .device();
                $(
                    $(
                    if dynamic_states.has_state(pipeline_state::$state::KIND) {
                        unsafe {
                            self.$field.cmd_set_dynamic(
                                device,
                                command_buffer,
                                alloc,
                            )
                        }
                    }
                    )?
                    $(
                    if dynamic_states.has_state(pipeline_state::$single_field_state::KIND) {
                        unsafe {
                            self.$single_field.cmd_set_dynamic(
                                device,
                                command_buffer,
                                alloc,
                            )
                        }
                    }
                    )?
                )*
            }
        }
    };
}
use make_state;
