use core::{
    ptr::NonNull,
    alloc,
};

use tuhka::vk;

use crate::*;
use sync::atomic::{self, AtomicU64};

use mem::alloc_vec::FixedVec32;
use mem::pack::{pack_alloc, pack_block};

pub(crate) struct BufferResource {
    pub buffer: Buffer,
    pub access: vk::AccessFlags2,
    pub stage: vk::PipelineStageFlags2,
}

pub(crate) struct ImageResource {
    pub view: ImageView,
    pub layout: vk::ImageLayout,
    pub access: vk::AccessFlags2,
    pub stage: vk::PipelineStageFlags2,
}

pub(crate) struct DescriptorSetResources {
    pub buffers: FixedVec32<BufferResource, AnyAllocator>,
    pub images: FixedVec32<ImageResource, AnyAllocator>,
    pub _samplers: FixedVec32<Sampler, AnyAllocator>,
}

/// Specifies parameters for [`DescriptorSet`] creation.
///
/// This **can** be used to create an [`DescriptorSet`] with
/// [`DescriptorPool::create_descriptor_set`].
#[derive(Clone, Copy)]
pub struct DescriptorSetAttributes<'a> {
    /// An optional debug tag of the set.
    pub tag: Option<&'a str>,
    /// The set index within `pipeline_layout` used to allocate this set.
    pub set: u32,
    /// The descriptor bindings used to create the set.
    ///
    /// # Valid usage
    /// - Each binding number in [`set`] inside the pipeline layout **must** be included in these
    ///   bindings.
    /// - For each binding:
    ///     - The [`BindingResources`] value **must** be compatible with the targeted binding. The
    ///       bindings descriptor type **must** match according to the table documented in the
    ///       [`BindingResources`] variant and the number of resources in the binding **must** match the
    ///       number of descriptors in the pipeline layout with the exception that the binding in the
    ///       pipeline layout has a variable descriptor count, in which case the number of bindings
    ///       **must** be less than or equal to the resolved descriptor count when creating the pipeline
    ///       layout.
    ///
    /// [`set`]: Self::set
    pub bindings: &'a [DescriptorBinding<'a>],
}

struct Inner {
    pool: DescriptorPool,
    handle: vk::DescriptorSet,
    pipeline_layout: PipelineLayout,
    set_index: u32,
    binding_numbers: FixedVec32<u32, AnyAllocator>,
    resources: DescriptorSetResources,
    ref_count: AtomicU64,
    pack_layout: alloc::Layout,
}

/// A descriptor set [allocated] from a [`DescriptorPool`].
///
/// This **can** be used to bind shader resources with
/// [`GeneralPipelineCommands::bind_descriptor_sets`].
///
/// [allocated]: DescriptorPool::create_descriptor_set
pub struct DescriptorSet {
    inner: NonNull<Inner>,
    tag: Option<NonNull<[u8]>>,
    alloc: AnyAllocator,
}

impl DescriptorSet {

    pub(super) unsafe fn new(
        pool: DescriptorPool,
        handle: vk::DescriptorSet,
        pipeline_layout: PipelineLayout,
        attributes: DescriptorSetAttributes<'_>,
        binding_numbers: FixedVec32<u32, AnyAllocator>,
        resources: DescriptorSetResources,
    ) -> Self {
        let alloc = binding_numbers.allocator().clone();
        let mut inner = NonNull::dangling();
        let mut tag_slice = None;
        let pack_allocation = if let Some(tag) = attributes.tag {
            let mut tag_ptr = NonNull::dangling();
            let allocation = pack_alloc(
                &alloc,
                [
                    pack_block(&mut inner, 1).unwrap(),
                    pack_block(&mut tag_ptr, tag.len()).unwrap(),
                ]
            ).expect("allocation with `alloc` failed");
            unsafe {
                tag.as_ptr()
                    .copy_to_nonoverlapping(
                        tag_ptr.as_ptr(),
                        tag.len()
                    );
                tag_slice = Some(NonNull::slice_from_raw_parts(
                    tag_ptr,
                    tag.len()
                ))
            }
            allocation
        } else {
            pack_alloc(
                &alloc,
                [
                    pack_block(&mut inner, 1).unwrap(),
                ]
            ).expect("allocation with `alloc` failed")
        };
        assert_eq!(pack_allocation.0.addr(), inner.addr());
        unsafe {
            inner.write(Inner {
                pool,
                handle,
                pipeline_layout,
                set_index: attributes.set,
                binding_numbers,
                resources,
                ref_count: AtomicU64::new(1),
                pack_layout: pack_allocation.1,
            });
        }
        if let Some(tag) = attributes.tag {
            log::trace!("created `DescriptorSet` `{tag}`");
        }
        Self { inner, tag: tag_slice, alloc, }
    }

    unsafe fn inner(&self) -> &Inner {
        unsafe {
            self.inner.as_ref()
        }
    }

    /// Returns the tag assigned to this set.
    #[inline]
    pub fn tag(&self) -> Option<&str> {
        Some(unsafe {
            let tag = self.tag?;
            str::from_utf8_unchecked(
                tag.as_ref()
            )
        })
    }

    /// Returns the [`PipelineLayout`] used to create this set.
    #[inline]
    pub fn pipeline_layout(&self) -> &PipelineLayout {
        unsafe {
            &self.inner().pipeline_layout
        }
    }

    /// Returns the set index of this descriptor set.
    #[inline]
    pub fn set_index(&self) -> u32 {
        unsafe {
            self.inner().set_index
        }
    }

    /// Returns a slice over the binding numbers of this set.
    #[inline]
    pub fn binding_numbers(&self) -> &[u32] {
        unsafe {
            &self.inner().binding_numbers
        }
    }

    #[inline]
    pub(crate) fn buffers(&self) -> &[BufferResource] {
        unsafe {
            &self.inner()
                .resources
                .buffers
        }
    }

    #[inline]
    pub(crate) fn images(&self) -> &[ImageResource] {
        unsafe {
            &self.inner()
                .resources
                .images
        }
    }

    #[inline]
    pub(crate) fn handle(&self) -> vk::DescriptorSet {
        unsafe {
            self.inner().handle
        }
    }
}

impl Clone for DescriptorSet
{

    #[inline]
    fn clone(&self) -> Self {
        unsafe {
            self.inner.as_ref().ref_count
                .add(1, atomic::Ordering::AcqRel);
        }
        Self {
            inner: self.inner,
            tag: self.tag,
            alloc: self.alloc.clone(),
        }
    }
}

impl Drop for DescriptorSet
{

    #[inline]
    fn drop(&mut self) {
        unsafe {
            let ref_count = self.inner.as_ref()
                .ref_count
                .fetch_sub(1, atomic::Ordering::AcqRel);
            if ref_count == 1 {
                self.inner().pool.free_descriptor_set(self.handle());
                if let Some(tag) = self.tag() {
                    log::trace!("freed `DescriptorSet` `{}`", str::from_utf8_unchecked(
                        tag.as_ref()
                    ))
                }
                let pack_layout = self.inner().pack_layout;
                self.inner.drop_in_place();
                self.alloc
                    .deallocate(self.inner.cast(), pack_layout);
            }
        }
    }
}
