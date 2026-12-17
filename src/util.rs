use core::{
    alloc,
    array,
    ptr::NonNull,
    cell::UnsafeCell,
};

use crate::mem::pack;

pub struct PackAllocMaybeTag {
    pub tag: Option<NonNull<[u8]>>,
    pub allocation: (NonNull<u8>, alloc::Layout),
}

pub fn pack_alloc_maybe_tag<const N: usize, const N_PLUS_1: usize>(
    blocks: [pack::PackBlock<'_>; N],
    tag: Option<&str>,
    alloc: &impl alloc::Allocator,
) -> Result<PackAllocMaybeTag, pack::PackAllocError> {
    if let Some(tag) = tag {
        let mut iter = blocks.into_iter();
        let mut tag_ptr = UnsafeCell::new(NonNull::dangling());
        let blocks: [pack::PackBlock; N_PLUS_1] = array::from_fn(|_| {
            iter.next()
                .unwrap_or_else(|| pack::pack_block(
                    unsafe { &mut *tag_ptr.get() },
                    tag.len()).unwrap()
                )
        });
        let allocation = pack::pack_alloc(alloc, blocks)?;
        unsafe {
            tag.as_ptr()
                .copy_to_nonoverlapping(
                    tag_ptr.get_mut().as_ptr(),
                    tag.len()
                );
        }
        let tag = NonNull::slice_from_raw_parts(
            *tag_ptr.get_mut(),
            tag.len()
        );
        Ok(PackAllocMaybeTag {
            tag: Some(tag),
            allocation,
        })
    } else {
        pack::pack_alloc(alloc, blocks)
            .map(|allocation| PackAllocMaybeTag { tag: None, allocation })
    }
}
