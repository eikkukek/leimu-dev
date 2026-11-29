use core::{
    marker::PhantomData,
    ops::{Deref, DerefMut},
    slice,
    hash::{self, Hash}
};

use crate::*;

use mem::{
    alloc_vec::{Vec32, self},
    reserve::ReserveError,
    iter::FromIteratorIn,
};

pub use alloc_vec::IntoIter;

/// A vector with a marker.
///
/// A wrapper around [`Vec32`] using [`AnyAllocator`].
///
/// See [`marked_vec`] and [`marked_vec_in`] for creating a vector.
pub struct MarkedVec<T, M = ()>(Vec32<T, AnyAllocator>, PhantomData<M>);

impl<T, M> Clone for MarkedVec<T, M>
    where T: Clone
{
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), self.1)
    }
}

impl<T, M> MarkedVec<T, M>
{

    /// Creates an empty vector.
    #[inline]
    pub fn new() -> Self {
        Self(Vec32::new_in(AnyAllocator::Global), PhantomData)
    }

    /// Creates an empty vector in an allocator.
    #[inline]
    pub fn new_in(alloc: AnyAllocator) -> Self {
        Self(Vec32::new_in(alloc), PhantomData)
    }

    #[doc(hidden)]
    #[inline]
    pub fn with_len(len: u32, value: T) -> Self
        where T: Clone
    {
        Self(Vec32
            ::with_len_in(len, value, AnyAllocator::Global).unwrap(),
            PhantomData
        )
    }

    #[doc(hidden)]
    #[inline]
    pub fn with_len_in(len: u32, value: T, alloc: AnyAllocator) -> Result<Self, ReserveError<()>>
        where T: Clone
    {
        Ok(Self(Vec32
            ::with_len_in(len, value, alloc)?,
            PhantomData
        ))
    }

    /// Returns the length of the vector.
    #[inline]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    /// Returns the allocated capacity of the vector.
    #[inline]
    pub fn capacity(&self) -> u32 {
        self.0.capacity()
    }

    /// Returns a slice over the contents of the vector.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        self.0.as_ref()
    }

    /// Returns a mutable slice over the contents of the vector.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self.0.as_mut()
    }

    /// Resizes the vector with the given closure.
    ///
    /// If `new_len` is less than the current length, this shrinks the vector.
    #[inline]
    pub fn resize_with<F>(&mut self, new_len: u32, f: F)
        where F: FnMut() -> T
    {
        self.0.resize_with(new_len, f);
    }

    /// Reserves space for the vector.
    #[inline]
    pub fn reserve(&mut self, new_capacity: u32) {
        self.0.reserve(new_capacity);
    }

    /// Resizes the vector with a clonable value.
    ///
    /// If `new_len` is less than the current length, this shrinks the vector.
    #[inline]
    pub fn resize(&mut self, new_len: u32, value: T)
        where T: Clone
    {
        self.0.resize_with(new_len, || value.clone());
    }

    /// Pushes an element to the end of the vector.
    #[inline]
    pub fn push(&mut self, value: T) {
        self.0.push(value);
    }

    /// Pushes an element to the end of the vector, returning a mutable refernce to the newly
    /// written value.
    #[inline]
    pub fn push_mut(&mut self, value: T) -> &mut T {
        self.0.push_mut(value)
    }

    /// Removes the last element of the vector and returns it, or `None` if the vector is empty.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        self.0.pop()
    }

    /// Removes all elements from the vector preserving its allocated capacity.
    #[inline]
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Inserts an element to the vector at the specified index.
    ///
    /// This panics if `index` is greater than the length of the vector.
    #[inline]
    pub fn insert(&mut self, index: usize, element: T) {
        self.0.insert(index, element);
    }

    /// Inserts an element to the vector at the specified index, returning a mutable reference to
    /// the newly written value.
    ///
    /// This panics if `index` is greater than the length of the vector.
    #[inline]
    pub fn insert_mut(&mut self, index: usize, element: T) -> &mut T {
        self.0.insert_mut(index, element)
    }

    #[inline]
    pub fn extend_from_slice(&mut self, slice: &[T])
        where T: Clone
    {
        self.0.extend(slice.iter().cloned());
    }

    /// Removes an element from the specified index.
    ///
    /// Panics if `index` is greater than or equal to the length of the vector.
    #[inline]
    pub fn remove(&mut self, index: usize) -> T {
        self.0.remove(index)
    }

    /// Retains all elements that satisfy the predicate, preserving the order of elements.
    #[inline]
    pub fn retain<F>(&mut self, mut f: F)
        where F: FnMut(&T) -> bool
    {
        self.0.retain_mut(|v| f(v));
    }

    /// Removes consecutive repeated elements from the vector according to a closure defined
    /// equality.
    #[inline]
    pub fn dedup_by<F>(&mut self, same_bucket: F)
        where F: FnMut(&mut T, &mut T) -> bool
    {
        self.0.dedup_by(same_bucket);
    }

    /// Removes consecutive repeated elements from the vector according to [`PartialEq`].
    #[inline]
    pub fn dedup(&mut self)
        where T: PartialEq
    {
        self.0.dedup_by(|a, b| (&*a).eq(&*b));
    }

    /// Removes consecutive repeated elements that resolve to a key implementing [`PartialEq`].
    pub fn dedup_by_key<F, K>(&mut self, mut key: F)
        where
            F: FnMut(&mut T) -> K,
            K: PartialEq,
    {
        self.0.dedup_by(|a, b| key(a).eq(&key(b)));
    }

    /// Retains all elements that satisfy the predicate that takes a mutable reference,
    /// preserving the order of elements.
    #[inline]
    pub fn retain_mut<F>(&mut self, f: F)
        where F: FnMut(&mut T) -> bool
    {
        self.0.retain_mut(f);
    }

    /// Removes an element from the specified index and replaces the value of that index with the
    /// last element of the vector if index is not the last index.
    ///
    /// This may be faster than [`remove`][Self::remove] but this doesn’t preserve the order of elements.
    ///
    /// Panics if `index` is greater than or equal to the length of the vector.
    #[inline]
    pub fn swap_remove(&mut self, index: usize) -> T {
        self.0.remove(index)
    }

    #[inline]
    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.as_slice().iter()
    }

    #[inline]
    pub fn iter_mut(&mut self) -> slice::IterMut<'_, T> {
        self.as_mut_slice().iter_mut()
    }
}
impl<T, M> Default for MarkedVec<T, M>
{
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}
impl<A, M> FromIterator<A> for MarkedVec<A, M>
{
    
    #[inline]
    fn from_iter<T: IntoIterator<Item = A>>(iter: T) -> Self {
        let vec: Vec32<A> = iter.into_iter().collect();
        let (ptr, len, capacity) = vec.into_parts();
        // SAFETY: `Vec32` uses `Global` alloc by default.
        Self(unsafe { Vec32::from_parts_in(ptr, len, capacity, AnyAllocator::Global) }, PhantomData)
    }
}
impl<A, M> FromIteratorIn<A> for MarkedVec<A, M>
{

    type Alloc = AnyAllocator;

    fn from_iter_in<I>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, leimu_mem::iter::FromIteratorInError>
        where
            I: IntoIterator<Item = A>,
            I::IntoIter: ExactSizeIterator
    {
        Ok(Self(iter.into_iter().collect_in(alloc)?, PhantomData))
    }
}
impl<A, M> Extend<A> for MarkedVec<A, M>
{
    #[inline]
    fn extend<T: IntoIterator<Item = A>>(&mut self, iter: T) {
        self.0.extend(iter);
    }
}
impl<'a, T, M> IntoIterator for &'a MarkedVec<T, M>  
{

    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a, T, M> IntoIterator for &'a mut MarkedVec<T, M>  
{

    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
impl<T, M> IntoIterator for MarkedVec<T, M>
{

    type Item = T;
    type IntoIter = IntoIter<T, AnyAllocator, u32>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl<T, M> AsRef<[T]> for MarkedVec<T, M>
{
    #[inline]
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T, M> AsMut<[T]> for MarkedVec<T, M>
{
    #[inline]
    fn as_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}
impl<T, M> Deref for MarkedVec<T, M>
{
    type Target = [T];
    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}
impl<T, M> DerefMut for MarkedVec<T, M>
{
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

use crate::__impl_slice_eq;

__impl_slice_eq! {
    [T: PartialEq<U>, M1, U, M2]
    MarkedVec<T, M1>, MarkedVec<U, M2>,
}
impl<T, M> Eq for MarkedVec<T, M> where T: Eq {}
__impl_slice_eq! {
    [T, M, U, const N: usize]
    MarkedVec<T, M>, [U; N],
    where T: PartialEq<U>
}
__impl_slice_eq! {
    [T, M, U, const N: usize]
    [U; N], MarkedVec<T, M>,
    where U: PartialEq<T>
}
__impl_slice_eq! {
    [T, M, U]
    MarkedVec<T, M>, &[U],
    where T: PartialEq<U>
}
__impl_slice_eq! {
    [T, M, U]
    &[U], MarkedVec<T, M>,
    where U: PartialEq<T>
}
__impl_slice_eq! {
    [T, M, U]
    MarkedVec<T, M>, &mut [U],
    where T: PartialEq<U>
}
__impl_slice_eq! {
    [T, M, U]
    &mut [U], MarkedVec<T, M>,
    where U: PartialEq<T>
}
__impl_slice_eq! {
    [T, M, U]
    MarkedVec<T, M>, [U],
    where T: PartialEq<U>
}
__impl_slice_eq! {
    [T, M, U]
    [U], MarkedVec<T, M>,
    where U: PartialEq<T>
}
impl<T, M> Hash for MarkedVec<T, M>
    where T: Hash
{
    #[inline]
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

/// Macro for creating [marked vectors] using the [`Global`] allocator.
///
/// See [`marker_vec_in`] for creating a vector in a custom allocator.
///
/// [marked vectors]: MarkedVec
/// [`Global`]: std::alloc::Global
///
/// # Example
/// ``` rust
/// # fn main() {
/// use leimu::marker_vec;
/// use leimu::pipeline_state::ColorBlendEnable;
/// let state1: ColorBlendEnable = marker_vec![true, false, true, true];
/// let state2: ColorBlendEnable = marker_vec![true; 4];
/// # }
/// ```
#[macro_export]
macro_rules! marked_vec {
    [$v:expr; $n:expr] => {
        $crate::vec::VecWrapper::with_len($v, $n)
    };
    [$($elem:expr),* $(,)?] => {
        $crate::vec::VecWrapper::from_iter([$($elem),*])
    };
}

/// Macro for creating [marked vectors] using a custom allocator.
///
/// See [`marked_vec`] for creating a vector in a the [`Global`] allocator.
///
/// [marked vectors]: MarkedVec
/// [`Global`]: std::alloc::Global
///
/// # Example
/// ``` rust
/// # fn main() 
/// {
/// # pub type MyAlloc = leimu::mem::arena::Arena;
/// use leimu::AnyAllocator;
/// use leimu::marked_vec_in;
/// use leimu::pipeline_state::ColorBlendEnable;
///
/// let alloc = AnyAllocator::Custom(MyAlloc::new(512).into());
/// let state1: ColorBlendEnable = marked_vec_in!(
///     [true, false, true, true] in alloc.clone()
/// ).unwrap();
/// let state2: ColorBlendEnable = marked_vec_in!(
///     [true; 4] in alloc.clone()
/// ).unwrap();
/// # }
/// ```
#[macro_export]
macro_rules! marked_vec_in {
    ([$v:expr; $n:expr] in $alloc:expr) => {
        $crate::vec::VecWrapper::with_len_in($v, $n, $alloc)
    };
    ([$($elem:expr),* $(,)?] in $alloc:expr) => {
        $crate::vec::VecWrapper::from_iter_in([$($elem),*], $alloc)
    };
}

pub struct MarkedSlice<'a, T, M = ()>(&'a [T], PhantomData<M>);

impl<T, M> Clone for MarkedSlice<'_, T, M>
    where T: Clone
{
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), self.1)
    }
}
