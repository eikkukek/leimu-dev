mod cache;
mod vertex;
mod state;

use core::num::NonZeroU32;

use crate::*;

pub use cache::*;
pub use state::*;
pub use vertex::*;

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
