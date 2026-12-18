//! A modern Vulkan graphics API for Rust.

#![warn(rustdoc::all)]
#![warn(missing_docs)]

pub mod errors;

pub(crate) mod sync;
mod any_allocator;
mod cow_in;
mod util;
pub mod sorted;
pub mod iter;
mod vk_callbacks;
mod string;
mod c_string;
mod env;
mod format;
mod flags;
mod enums;
mod structs;
mod const_name;
mod version;
mod instance;
mod limits;
mod gpu;
mod features;
mod memory;
mod device;
mod commands;
mod pipeline;
mod address;
pub mod attributes;
mod sampler;
mod image;
mod buffer;
mod surface;
mod swapchain;
mod shader;
mod descriptor;
mod queries;
mod statics;

pub(crate) mod macros;

pub use leimu_mem as mem;
pub use leimu_spirv as spirv;
pub use spirv_tools;
pub use bytemuck;

pub use errors::prelude::*;

pub use sorted::Sorted;
#[doc(hidden)]
pub use cow_in::*;
pub use string::CompactStr;
pub use c_string::CompactCStr;
pub use version::Version;
pub use format::*;
pub use flags::*;
pub use enums::*;
pub use structs::*;
pub use instance::*;
pub use limits::*;
pub use gpu::*;
pub use commands::*;
pub use memory::*;
pub use device::*;
pub use pipeline::*;
pub use address::*;
pub use sampler::*;
pub use image::*;
pub use buffer::*;
pub use surface::*;
pub use swapchain::*;
pub use queries::*;
pub use shader::*;
pub use descriptor::*;
pub(crate) use env::*;

pub use raw_window_handle;

pub(crate) use const_name::ConstName;
pub(crate) use ahash::AHashMap as HashMap;
pub(crate) use ahash::AHashSet as HashSet;
pub(crate) type IndexMap<K, V> = indexmap::IndexMap<K, V, ahash::RandomState>;
//pub(crate) type IndexSet<T> = indexmap::IndexSet<T, ahash::RandomState>;
pub(crate) use statics::*;
pub(crate) use macros::*;
pub use spirv::include_spirv;
/// A scalar type in a shader.
pub type ScalarType = spirv::reflect::ScalarType;

pub use any_allocator::*;

pub(crate) trait Arced: Sized {

    fn arced(self) -> sync::Arc<Self> {
        sync::Arc::new(self)
    }
}

impl<T: Sized> Arced for T {}

pub use features::prelude::*;

/// Vulkan API version 1.0.
pub const VULKAN_API_VERSION_1_0: Version = Version(tuhka::vk::API_VERSION_1_0);
/// Vulkan API version 1.1.
pub const VULKAN_API_VERSION_1_1: Version = Version(tuhka::vk::API_VERSION_1_1);
/// Vulkan API version 1.2.
pub const VULKAN_API_VERSION_1_2: Version = Version(tuhka::vk::API_VERSION_1_2);
/// Vulkan API version 1.3.
pub const VULKAN_API_VERSION_1_3: Version = Version(tuhka::vk::API_VERSION_1_3);
/// Vulkan API version 1.4.
pub const VULKAN_API_VERSION_1_4: Version = Version(tuhka::vk::API_VERSION_1_4);

pub(crate) fn default<T: Default>() -> T {
    T::default()
}

pub(crate) trait With: Sized {

    #[inline]
    fn with<F: FnOnce(Self) -> Self>(self, f: F) -> Self {
        f(self)
    }
}

impl<T: Sized> With for T {}

pub(crate) fn eq<T: Eq + ?Sized>(a: &T, b: &T) -> bool {
    a == b
}

use core::alloc::Allocator;

/// [`Allocator`] + [`Send`] + [`Sync`]
///
/// [`Allocator`]: core::alloc::Allocator
pub trait AllocatorSendSync: Allocator + Send + Sync {}
impl<T: Allocator + Send + Sync> AllocatorSendSync for T {}

impl Format {

    /// Gets the [`ImageAspects`] of this format.
    #[inline]
    pub fn aspects(self) -> ImageAspects {
        let mut aspects = ImageAspects::empty();
        aspects.set(ImageAspects::COLOR, self.numeric_format_color().is_some() );
        aspects.set(ImageAspects::DEPTH, self.numeric_format_depth().is_some() );
        aspects.set(ImageAspects::STENCIL, self.numeric_format_stencil().is_some());
        aspects
    }
}

use mem::iter::CollectIn;
use iter::IteratorExt;

/// Constructs [`Duration`] from seconds in `f32`.
///
/// [`Duration`]: core::time::Duration
#[inline]
pub fn duration_from_secs(secs: f32) -> core::time::Duration {
    core::time::Duration::from_secs_f32(secs)
}

trait NonNullExt<T> {

    unsafe fn iter(&self) -> ::core::slice::Iter<'_ ,T>;
}

impl<T> NonNullExt<T> for ::core::ptr::NonNull<[T]> {

    #[inline]
    unsafe fn iter(&self) -> ::core::slice::Iter<'_ ,T> {
        unsafe {
            self.as_ref().iter()
        }
    }
}
