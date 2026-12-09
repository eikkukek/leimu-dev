#![doc(hidden)]

use core::{
    ops::Deref,
    alloc::Allocator,
    borrow::Borrow,
};

use crate::mem::iter::{CollectIn, FromIteratorInError};

pub trait ToOwnedIn<A: Allocator>
    where Self::OwnedIn: Borrow<Self>,
{

    type OwnedIn;
    type Error;

    fn to_owned_in(&self, alloc: A) -> Result<Self::OwnedIn, Self::Error>;
}

pub enum CowIn<'a, T, A>
    where
        T: ?Sized + ToOwnedIn<A>,
        A: Allocator,
{
    Borrowed(&'a T),
    Owned(T::OwnedIn)
}

impl<'a, T, A> CowIn<'a, T, A>
    where
        T: ?Sized + ToOwnedIn<A>,
        A: Allocator,
{
    
    #[inline]
    pub fn into_owned_in(self, alloc: A) -> Result<T::OwnedIn, T::Error> {
        match self {
            Self::Borrowed(x) => {
                x.to_owned_in(alloc)
            },
            Self::Owned(o) => Ok(o)
        }
    }

    #[inline]
    pub fn into_static(self, alloc: A) -> Result<CowIn<'static, T, A>, T::Error> {
        match self {
            Self::Borrowed(x) => {
                Ok(CowIn::Owned(x.to_owned_in(alloc)?))
            },
            Self::Owned(x) => {
                Ok(CowIn::Owned(x))
            },
        }
    }

    #[inline]
    pub fn to_mut_in(&mut self, alloc: A) -> Result<&mut T::OwnedIn, T::Error> {
        Ok(match self {
            Self::Borrowed(x) => {
                *self = Self::Owned(x.to_owned_in(alloc)?);
                let Self::Owned(o) = self else {
                    unsafe {
                        core::hint::unreachable_unchecked();
                    }
                };
                o
            },
            Self::Owned(o) => o,
        })
    }
}

impl<'a, T, A> Clone for CowIn<'a, T, A>
    where
        T: ?Sized + ToOwnedIn<A>,
        A: Allocator,
        T::OwnedIn: Clone,
{
    #[inline]
    fn clone(&self) -> Self {
        match self {
            Self::Borrowed(b) => Self::Borrowed(b),
            Self::Owned(o) => Self::Owned(o.clone()),
        }
    }
}

impl<'a, T, A> Deref for CowIn<'a, T, A>
    where
        T: ?Sized + ToOwnedIn<A>,
        A: Allocator,
{

    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(b) => b,
            Self::Owned(o) => <T::OwnedIn as Borrow<T>>::borrow(o),
        }
    }
}

impl<'a, T, A> Default for CowIn<'a, [T], A>
    where
        T: Clone,
        A: Allocator,
{
    #[inline]
    fn default() -> Self {
        Self::Borrowed(&[])
    }
}

impl<T, A: Allocator> ToOwnedIn<A> for [T]
    where T: Clone
{

    type OwnedIn = Vec<T, A>;
    type Error = FromIteratorInError;

    #[inline]
    fn to_owned_in(&self, alloc: A) -> Result<Self::OwnedIn, Self::Error> {
        self.iter()
            .cloned()
            .collect_in(alloc)
    }
}
