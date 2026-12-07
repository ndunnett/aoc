use std::{
    marker::PhantomData,
    mem::MaybeUninit,
    ops::{Index, IndexMut},
    slice::SliceIndex,
};

use crate::utility::{Guard, True, Usizeable};

/// Ensures that `LenType` is large enough for a given `CAPACITY` at compile time.
///
/// ```compile_fail
/// # use aoc::MicroVec;
/// // Fails to compile, because `u8::MAX` < 256
/// _ = MicroVec::<u8, 256, u8>::new();
/// ```
pub struct LenTypeBigEnough<const CAPACITY: usize, LenType: const Usizeable> {
    marker: PhantomData<LenType>,
}

impl<const CAPACITY: usize, LenType: const Usizeable> True for LenTypeBigEnough<CAPACITY, LenType> where
    Guard<{ LenType::max_value() >= CAPACITY }>: True
{
}

/// Work in progress minimal implementation of a high performance, heapless, const-friendly vector.
///
/// Should not be used if you rely on elements being dropped, due to `MicroVec<T, ...>` implementing `Copy` where `T: Copy`,
/// and specialised `Drop` implementations being forbidden, `Drop` will never be called for `T`.
pub struct MicroVec<T, const CAPACITY: usize, LenType: const Usizeable>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    data: [MaybeUninit<T>; CAPACITY],
    len: LenType,
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    /// Creates an empty vector with room for `CAPACITY` elements.
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            data: [const { MaybeUninit::uninit() }; CAPACITY],
            len: LenType::zero(),
        }
    }

    /// Returns a raw pointer to the start of the backing array.
    #[inline(always)]
    pub const fn as_ptr(&self) -> *const T {
        self.data.as_ptr() as *const T
    }

    /// Returns a mutable raw pointer to the start of the backing array.
    #[inline(always)]
    pub const fn as_mut_ptr(&mut self) -> *mut T {
        self.data.as_mut_ptr() as *mut T
    }

    /// Borrows the initialized elements as a slice.
    #[inline(always)]
    pub const fn as_slice(&self) -> &[T] {
        let (initialized, _) = self.data.split_at(self.len());
        unsafe { initialized.assume_init_ref() }
    }

    /// Borrows the initialized elements as a mutable slice.
    #[inline(always)]
    pub const fn as_mut_slice(&mut self) -> &mut [T] {
        let len = self.len();
        let (initialized, _) = self.data.split_at_mut(len);
        unsafe { initialized.assume_init_mut() }
    }

    /// Returns the number of elements in the vector.
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len.as_usize()
    }

    /// Returns the maximum number of elements the vector can hold.
    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        CAPACITY
    }

    /// Returns whether the vector contains no elements.
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len.is_zero()
    }

    /// Returns whether the vector has reached capacity.
    #[inline(always)]
    pub const fn is_full(&self) -> bool {
        self.len() == self.capacity()
    }

    /// Removes all elements without dropping them.
    #[inline(always)]
    pub const fn clear(&mut self) {
        self.len = LenType::zero();
    }

    /// Appends `value`. Panics if the vector is full.
    #[inline(always)]
    pub const fn push(&mut self, value: T) {
        if self.is_full() {
            panic!("exceeded capacity")
        } else {
            unsafe {
                self.push_unchecked(value);
            }
        }
    }

    /// Inserts `value` at `index`. Panics if the vector is full or `index > self.len()`.
    #[inline(always)]
    pub const fn insert(&mut self, index: usize, value: T) {
        if self.is_full() || index > self.len() {
            panic!("index out of bounds")
        } else {
            unsafe {
                self.insert_unchecked(index, value);
            }
        }
    }

    /// Removes and returns the last element, or `None` if empty.
    #[inline(always)]
    pub const fn pop(&mut self) -> Option<T> {
        if !self.is_empty() {
            Some(unsafe { self.pop_unchecked() })
        } else {
            None
        }
    }

    /// Removes and returns the element at `index`, shifting later elements left.
    /// Panics if `index >= self.len()`.
    #[inline(always)]
    pub const fn remove(&mut self, index: usize) -> T {
        self.try_remove(index).expect("no element to remove")
    }

    /// Like [`remove`](Self::remove), but returns `None` if `index` is out of bounds.
    #[inline(always)]
    pub const fn try_remove(&mut self, index: usize) -> Option<T> {
        if !self.is_empty() && index < self.len() {
            Some(unsafe { self.remove_unchecked(index) })
        } else {
            None
        }
    }

    /// Borrows the element at `index`, or returns `None` if out of bounds.
    #[inline(always)]
    pub fn get(&self, index: usize) -> Option<&T> {
        if index < self.len() {
            Some(unsafe { self.get_unchecked(index) })
        } else {
            None
        }
    }

    /// Mutably borrows the element at `index`, or returns `None` if out of bounds.
    #[inline(always)]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < self.len() {
            Some(unsafe { self.get_mut_unchecked(index) })
        } else {
            None
        }
    }

    /// Creates a vector from its backing array and logical length.
    ///
    /// # Safety
    /// `len.as_usize()` must be at most `CAPACITY`. Each slot in
    /// `data[..len.as_usize()]` must contain a live, initialized `T` whose
    /// ownership is transferred to the vector.
    #[inline(always)]
    pub const unsafe fn from_raw_parts(data: [MaybeUninit<T>; CAPACITY], len: LenType) -> Self {
        Self { data, len }
    }

    /// Sets the length without initializing new elements or dropping removed ones.
    ///
    /// # Safety
    /// `len.as_usize()` must be at most `CAPACITY`. Every slot in the new
    /// prefix `0..len.as_usize()` must already contain a live, initialized
    /// `T` owned by the vector, including any newly exposed slots.
    #[inline(always)]
    pub const unsafe fn set_len(&mut self, len: LenType) {
        self.len = len;
    }

    /// Returns a raw pointer at offset `index` from the start of the array.
    ///
    /// # Safety
    /// `index <= CAPACITY` is required to form the pointer. At `CAPACITY`
    /// the pointer is one past the array and must not be dereferenced.
    /// Only slots in `0..self.len()` are guaranteed to hold a live `T`.
    #[inline(always)]
    pub const unsafe fn ptr_to(&self, index: usize) -> *const T {
        unsafe { self.as_ptr().add(index) }
    }

    /// Returns a mutable raw pointer at offset `index` from the start of the array.
    ///
    /// # Safety
    /// `index <= CAPACITY` is required to form the pointer. At `CAPACITY`
    /// the pointer is one past the array and must not be dereferenced.
    /// A spare slot can be initialized with `write`; it must hold a live
    /// `T` before it can be read or borrowed as `T`.
    #[inline(always)]
    pub const unsafe fn mut_ptr_to(&mut self, index: usize) -> *mut T {
        unsafe { self.as_mut_ptr().add(index) }
    }

    /// Appends `value` without checking capacity.
    ///
    /// # Safety
    /// `self.len() < CAPACITY` is required.
    #[inline(always)]
    pub const unsafe fn push_unchecked(&mut self, value: T) {
        unsafe { self.mut_ptr_to(self.len()).write(value) };
        self.len.increment();
    }

    /// Inserts `value` at `index` without checking bounds or capacity.
    ///
    /// # Safety
    /// Both `index <= self.len()` and `self.len() < CAPACITY` are required.
    #[inline(always)]
    pub const unsafe fn insert_unchecked(&mut self, index: usize, value: T) {
        unsafe {
            let slot = self.as_mut_ptr().add(index);
            std::ptr::copy(slot, slot.add(1), self.len() - index);
            slot.write(value);
            self.len.increment();
        }
    }

    /// Removes and returns the last element without checking the length.
    ///
    /// # Safety
    /// `self.len() > 0` is required.
    #[inline(always)]
    pub const unsafe fn pop_unchecked(&mut self) -> T {
        self.len.decrement();
        unsafe { self.ptr_to(self.len()).read() }
    }

    /// Removes and returns the element at `index` without checking bounds.
    ///
    /// # Safety
    /// `index < self.len()` is required.
    #[inline(always)]
    pub const unsafe fn remove_unchecked(&mut self, index: usize) -> T {
        unsafe {
            let slot = self.as_mut_ptr().add(index);
            let item = slot.read();
            std::ptr::copy(slot.add(1), slot, self.len() - index - 1);
            self.len.decrement();
            item
        }
    }

    /// Borrows the element at `index` without checking bounds.
    ///
    /// # Safety
    /// `index < self.len()` is required so the reference points to a live `T`.
    #[inline(always)]
    pub const unsafe fn get_unchecked(&self, index: usize) -> &T {
        unsafe { self.ptr_to(index).as_ref_unchecked() }
    }

    /// Mutably borrows the element at `index` without checking bounds.
    ///
    /// # Safety
    /// `index < self.len()` is required so the reference points to a live `T`.
    #[inline(always)]
    pub const unsafe fn get_mut_unchecked(&mut self, index: usize) -> &mut T {
        unsafe { self.mut_ptr_to(index).as_mut_unchecked() }
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
    for<'a> &'a T: PartialEq,
{
    /// Keeps the first element of each run of equal elements without dropping the duplicates.
    pub fn dedup(&mut self) {
        if self.len() < 2 {
            return;
        }

        let mut start = 1;

        loop {
            while start < self.len() {
                if unsafe { self.get_unchecked(start) == self.get_unchecked(start - 1) } {
                    break;
                }

                start += 1;
            }

            if start == self.len() {
                return;
            }

            let mut end = start + 1;

            while end < self.len() {
                if unsafe { self.get_unchecked(end) != self.get_unchecked(end - 1) } {
                    break;
                }

                end += 1;
            }

            let tail_len = self.len() - end;

            unsafe {
                let base = self.as_mut_ptr();
                std::ptr::copy(base.add(end), base.add(start), tail_len);
            }

            self.len = LenType::from_usize(start + tail_len);
        }
    }
}

/// Ensures that the given `MicroVec` type is large enough for a given array at compile time.
///
/// ```compile_fail
/// # use aoc::MicroVec;
/// // Fails to compile, because `arr.len()` > 2
/// let arr = [1u8, 2, 3];
/// _ = MicroVec::<u8, 2, u8>::from(arr);
/// ```
pub struct VecBigEnough<const VEC_SIZE: usize, const ARRAY_SIZE: usize>;

impl<const VEC_SIZE: usize, const ARRAY_SIZE: usize> True for VecBigEnough<VEC_SIZE, ARRAY_SIZE> where
    Guard<{ VEC_SIZE >= ARRAY_SIZE }>: True
{
}

impl<T: Copy, const CAPACITY: usize, LenType: const Usizeable, const N: usize> From<[T; N]>
    for MicroVec<T, CAPACITY, LenType>
where
    VecBigEnough<CAPACITY, N>: True,
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    fn from(value: [T; N]) -> Self {
        let mut vec = Self::new();

        unsafe {
            std::ptr::copy_nonoverlapping(value.as_ptr(), vec.as_mut_ptr(), N);
        }

        vec.len = LenType::from_usize(N);
        vec
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> Default for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> FromIterator<T>
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut vec = Self::new();

        for value in iter {
            vec.push(value);
        }

        vec
    }
}

impl<T: Clone, const CAPACITY: usize, LenType: const Usizeable> Clone
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    fn clone(&self) -> Self {
        let mut cloned = Self::new();
        let src = self.as_slice();
        cloned.data[..src.len()].write_clone_of_slice(src);
        cloned.len = self.len;
        cloned
    }
}

impl<T: Copy, const CAPACITY: usize, LenType: const Usizeable> Copy
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
}

pub struct IntoIter<T, const CAPACITY: usize, LenType: const Usizeable>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    vec: MicroVec<T, CAPACITY, LenType>,
    index: usize,
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> IntoIterator
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Item = T;
    type IntoIter = IntoIter<T, CAPACITY, LenType>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        Self::IntoIter {
            vec: self,
            index: 0,
        }
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> Iterator for IntoIter<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Item = T;

    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let exact = self.len();
        (exact, Some(exact))
    }

    #[inline(always)]
    fn count(self) -> usize
    where
        Self: Sized,
    {
        self.len()
    }

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.vec.len() {
            let item = unsafe { self.vec.ptr_to(self.index).read() };
            self.index += 1;
            Some(item)
        } else {
            None
        }
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> ExactSizeIterator
    for IntoIter<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    fn len(&self) -> usize {
        self.vec.len() - self.index
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> std::iter::FusedIterator
    for IntoIter<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
}

// `Deref` into slices

impl<T, const CAPACITY: usize, LenType: const Usizeable> std::ops::Deref
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Target = [T];

    #[inline(always)]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable> std::ops::DerefMut
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

// Blanket trait implementations, defer actual implementation to std::slice by dereferencing

impl<T, const CAPACITY: usize, LenType: const Usizeable, I: SliceIndex<[T]>> Index<I>
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Output = I::Output;

    fn index(&self, index: I) -> &Self::Output {
        &(**self)[index]
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable, I: SliceIndex<[T]>> Index<I>
    for Box<MicroVec<T, CAPACITY, LenType>>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Output = I::Output;

    fn index(&self, index: I) -> &Self::Output {
        &(**self)[index]
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable, I: SliceIndex<[T]>> IndexMut<I>
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut (**self)[index]
    }
}

impl<T, const CAPACITY: usize, LenType: const Usizeable, I: SliceIndex<[T]>> IndexMut<I>
    for Box<MicroVec<T, CAPACITY, LenType>>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut (**self)[index]
    }
}

impl<'a, T, const CAPACITY: usize, LenType: const Usizeable> IntoIterator
    for &'a MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T, const CAPACITY: usize, LenType: const Usizeable> IntoIterator
    for &'a Box<MicroVec<T, CAPACITY, LenType>>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T, const CAPACITY: usize, LenType: const Usizeable> IntoIterator
    for &'a mut MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<'a, T, const CAPACITY: usize, LenType: const Usizeable> IntoIterator
    for &'a mut Box<MicroVec<T, CAPACITY, LenType>>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T: std::fmt::Debug, const CAPACITY: usize, LenType: const Usizeable> std::fmt::Debug
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}

impl<T: std::hash::Hash, const CAPACITY: usize, LenType: const Usizeable> std::hash::Hash
    for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    #[inline(always)]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (**self).hash(state)
    }
}

impl<T: PartialEq, const CAPACITY: usize, LenType: const Usizeable>
    PartialEq<MicroVec<T, CAPACITY, LenType>> for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    #[inline(always)]
    fn eq(&self, other: &MicroVec<T, CAPACITY, LenType>) -> bool {
        (**self).eq(&**other)
    }
}

impl<T: PartialOrd, const CAPACITY: usize, LenType: const Usizeable>
    PartialOrd<MicroVec<T, CAPACITY, LenType>> for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    #[inline(always)]
    fn partial_cmp(&self, other: &MicroVec<T, CAPACITY, LenType>) -> Option<std::cmp::Ordering> {
        (**self).partial_cmp(&**other)
    }
}

impl<T: Eq, const CAPACITY: usize, LenType: const Usizeable> Eq for MicroVec<T, CAPACITY, LenType> where
    LenTypeBigEnough<CAPACITY, LenType>: True
{
}

impl<T: Ord, const CAPACITY: usize, LenType: const Usizeable> Ord for MicroVec<T, CAPACITY, LenType>
where
    LenTypeBigEnough<CAPACITY, LenType>: True,
{
    #[inline(always)]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (**self).cmp(&**other)
    }
}

/// Shorthand for constructing a [`MicroVec`] from an array literal.
///
/// 1. Push-type (const friendly), which constructs a new [`MicroVec`] and pushes elements sequentially.
///    The first argument must be an expression wrapped in curly braces which evaluates to a valid [`MicroVec`],
///    the second argument must be an array literal (although an array won't actually be constructed).
/// ```
/// # use aoc::{microvec, MicroVec};
/// let vec = microvec!({ MicroVec::<u8, 10, u8>::new() } => [0; 10]);
/// ```
///
/// 2. Copy-type (more performant), which constructs an array and copies it into a [`MicroVec`].
///    The first argument must be a valid type specifier of a [`MicroVec`], and the second argument must be
///    an array literal which will be constructed and then copied into a [`MicroVec`]. `T` must implement `Copy`.
/// ```
/// # use aoc::{microvec, MicroVec};
/// let vec = microvec!(MicroVec::<u8, 10, u8> => [1, 2, 3, 4, 5]);
/// ```
#[macro_export]
macro_rules! microvec {
    ( { $t:expr } => [$( $x:expr ),*] ) => {
        {
            let mut vec = $t;
            $(vec.push($x);)*
            vec
        }
    };
    ( { $t:expr } => [$x:expr; $count:expr] ) => {
        {
            let mut vec = $t;
            let mut i = 0;
            assert!($count <= vec.capacity() - vec.len(), "exceeded capacity");

            while i < $count {
                vec.push($x);
                i += 1;
            }

            vec
        }
    };
    ( $t:ty => [$( $x:expr ),*] ) => {
        {
            ::core::convert::Into::<$t>::into([$($x,)*])
        }
    };
    ( $t:ty => [$x:expr; $count:expr] ) => {
        {
            ::core::convert::Into::<$t>::into([$x; $count])
        }
    };
}

#[cfg(test)]
mod tests;
