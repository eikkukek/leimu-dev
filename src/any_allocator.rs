use std::alloc;

use core::{
    mem::{
        ManuallyDrop,
        MaybeUninit,
    },
    ops::Deref,
};

use crate::*;

use sync::Arc;

union Inner {
    arc: ManuallyDrop<MaybeUninit<Arc<dyn Allocator + Send + Sync>>>,
    zst: (*const (), *const ()),
}

impl Drop for Inner {

    #[inline]
    fn drop(&mut self) {
        unsafe {
            let zst = self.zst;
            if !zst.0.is_null()
                || !zst.1.is_null()
            {
                self.arc.assume_init_drop();
            }
        }
    }
}

impl Deref for Inner {

    type Target = dyn Allocator + Send + Sync;

    #[inline]
    fn deref(&self) -> &Self::Target {
        unsafe {
            let zst = self.zst;
            if !zst.0.is_null()
                || !zst.1.is_null()
            {
                self.arc.assume_init_ref()
            } else {
                &alloc::Global
            }
        }
    }
}

impl Clone for Inner {
    #[inline]
    fn clone(&self) -> Self {
         unsafe {
            let zst = self.zst;
            if !zst.0.is_null()
                || !zst.1.is_null()
            {
                Self {
                    arc: ManuallyDrop::new(MaybeUninit::new(
                        self.arc.assume_init_ref().clone(),
                    ))
                }
            } else {
                Self { zst, }
            }
        }       
    }
}

unsafe impl Send for AnyAllocator {}
unsafe impl Sync for AnyAllocator {}

/// A wrapper around some allocator implementing [`Allocator`] (and [`Send`] and [`Sync`].
///
/// To create this trait object, use [`Self::global`] to create an allocator that uses the
/// [global allocator], or [`Self::custom`] to create a wrapper around a custom allocator.
///
/// [global allocator]: alloc::Global
#[derive(Clone)]
pub struct AnyAllocator {
    inner: Inner,
}

impl AnyAllocator {

    /// Creates a global allocator.
    #[inline]
    pub fn global() -> Self {
        Self { inner: Inner {
            zst: (::core::ptr::null(), ::core::ptr::null())
        }}
    }

    /// Creates an `Self` from a custom `allocator` value.
    #[inline]
    pub fn custom(allocator: Arc<dyn Allocator + Send + Sync>) -> Self
    {
        Self { inner: Inner {
            arc: ManuallyDrop::new(MaybeUninit::new(
                allocator,
            ))
        }}
    }
}

impl Default for AnyAllocator {

    #[inline]
    fn default() -> Self {
        Self::global()
    }
}

unsafe impl Allocator for AnyAllocator {

    #[inline]
    fn allocate(&self, layout: alloc::Layout) -> Result<std::ptr::NonNull<[u8]>, alloc::AllocError> {
        self.inner.allocate(layout)
    }

    #[inline]
    fn allocate_zeroed(&self, layout: alloc::Layout) -> Result<std::ptr::NonNull<[u8]>, alloc::AllocError> {
        self.inner.allocate_zeroed(layout)
    }

    #[inline]
    unsafe fn deallocate(&self, ptr: std::ptr::NonNull<u8>, layout: alloc::Layout) {
        unsafe {
            self.inner.deallocate(ptr, layout)
        }
    }

    #[inline]
    unsafe fn grow(
        &self,
        ptr: std::ptr::NonNull<u8>,
        old_layout: alloc::Layout,
        new_layout: alloc::Layout,
    ) -> Result<std::ptr::NonNull<[u8]>, alloc::AllocError>
    {
        unsafe {
            self.inner.grow(ptr, old_layout, new_layout)
        }
    }

    #[inline]
    unsafe fn grow_zeroed(
        &self,
        ptr: std::ptr::NonNull<u8>,
        old_layout: alloc::Layout,
        new_layout: alloc::Layout,
    ) -> Result<std::ptr::NonNull<[u8]>, alloc::AllocError>
    {
        unsafe {
            self.inner.grow_zeroed(ptr, old_layout, new_layout)
        }
    }

    #[inline]
    unsafe fn shrink(
        &self,
        ptr: std::ptr::NonNull<u8>,
        old_layout: alloc::Layout,
        new_layout: alloc::Layout,
    ) -> Result<std::ptr::NonNull<[u8]>, alloc::AllocError>
    {
        unsafe {
            self.inner.shrink(ptr, old_layout, new_layout)
        }
    }
}

/// Constructs [`AnyAllocator`] from allocator `allocator`.
pub fn any_allocator(allocator: Arc<dyn Allocator + Send + Sync>) -> AnyAllocator {
    AnyAllocator::custom(allocator)
}
