/// Implements [`Display`][1] for [`bitflags`].
///
/// [1]: ::core::fmt::Display
macro_rules! __bitflags_display {
    ($name:ident) => {
        impl ::core::fmt::Display for $name {

            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let mut iter = self.iter_names();
                let unknown_bits = self.bits() & !Self::all().bits();
                if let Some((first, _)) = iter.next() {
                    write!(f, "{first}")?;
                    for (rest, _) in iter {
                        write!(f, " | {rest}")?;
                    }
                    if unknown_bits != 0 {
                        write!(f, "| {unknown_bits:b}")?;
                    }
                    Ok(())
                } else {
                    if unknown_bits != 0 {
                        write!(f, "{unknown_bits:b}")
                    } else {
                        write!(f, "0x0")
                    }
                }
            }
        }       
    };
}
pub(super) use __bitflags_display;

macro_rules! __impl_slice_eq {
    (
        [$($vars:tt)*]
        $lhs:ty,
        $rhs:ty $(,)?
        $(where $($where:tt)*)?
    ) => {
        impl<$($vars)*> PartialEq<$rhs> for $lhs
            $(where $($where)*)?
        {

            #[inline]
            fn eq(&self, other: &$rhs) -> bool {
                self[..] == other[..]
            }
        }
    };
}
pub(super) use __impl_slice_eq;

macro_rules! __id {
    (
        $(#[$outer:meta])*
        $name:ident
    ) => {
        $(#[$outer])*
        #[repr(transparent)]
        #[derive(Clone, Copy, $crate::bytemuck::ByteEq, $crate::bytemuck::ByteHash, Debug)]
        pub struct $name(u64);
        unsafe impl $crate::bytemuck::NoUninit for $name {}

        impl $name {

            fn next() -> Self {
                use $crate::sync::atomic;
                static NEXT_ID: atomic::AtomicU64 = atomic::AtomicU64::new(0);
                Self(NEXT_ID.fetch_add(1, atomic::Ordering::AcqRel))
            }
        }
    };
}
pub(super) use __id;

macro_rules! __variant_some {
    ($e_first:ident $(::$e:ident)* = $value:expr) => {
        {
            if let $e_first$(::$e)*(x) = $value {
                Some(x)
            } else {
                None
            }
        }
    };
}
pub(super) use __variant_some;

macro_rules! __ref_counted {
    ($ty:ident) => {
        impl Clone for $ty {

            #[inline]
            fn clone(&self) -> Self {
                unsafe {
                    self.inner
                        .as_ref()
                        .ref_count
                        .add(1, sync::atomic::Ordering::AcqRel);
                }
                Self {
                    inner: self.inner,
                    alloc: self.alloc.clone(),
                }
            }
        }
        impl Drop for $ty {

            #[inline]
            fn drop(&mut self)  {
                unsafe {
                    let ref_count = self.inner.as_ref()
                        .ref_count
                        .fetch_sub(1, sync::atomic::Ordering::AcqRel);
                    if ref_count == 1 {
                        let pack_layout = self.inner().pack_layout;
                        self.inner.drop_in_place();
                        ::core::alloc::Allocator::deallocate(
                            &self.alloc, self.inner.cast(), pack_layout
                        )
                    }
                }
            }
        }
    };
}
pub(super) use __ref_counted;
