/// Unsigned integer types supported as lengths and indices.
///
/// Built-in implementations are limited to integers no wider than the target's `usize`.
///
/// # Safety
/// Implementors must uphold these rules at compile time and at run time:
///
/// - `max_value()` is a fixed bound. Every `usize` from zero through that
///   bound must be exactly representable.
/// - `zero()` represents 0. For any length `n` in range, `from_usize(n)`
///   represents `n`, `as_usize()` returns `n`, and `is_zero()` is `n == 0`.
///   A copy represents the same length and can be updated independently.
/// - `increment()` and `decrement()` change the represented length by
///   exactly one in the indicated direction when the result is in range.
///
/// None of these operations may panic for in-range inputs and results.
/// Out-of-range operations may panic or truncate, but must remain memory-safe.
pub const unsafe trait Usizeable: Copy {
    fn from_usize(value: usize) -> Self;
    fn as_usize(self) -> usize;
    fn increment(&mut self);
    fn decrement(&mut self);
    fn zero() -> Self;
    fn is_zero(&self) -> bool;
    fn max_value() -> usize;
}

macro_rules! usizeable_impl {
    ($($t:ty),+) => { $(
        // SAFETY: Unsigned casts and arithmetic are exact and cannot panic
        // within the range shared by this integer type and `usize`.
        const unsafe impl Usizeable for $t {
            #[inline(always)]
            fn from_usize(value: usize) -> Self { value as Self }
            #[inline(always)]
            fn as_usize(self) -> usize { self as usize }
            #[inline(always)]
            fn increment(&mut self) { *self += 1; }
            #[inline(always)]
            fn decrement(&mut self) { *self -= 1; }
            #[inline(always)]
            fn zero() -> Self { 0 }
            #[inline(always)]
            fn is_zero(&self) -> bool { *self == 0 }
            #[inline(always)]
            fn max_value() -> usize { Self::MAX as usize }
        }

    )+ };
}

usizeable_impl!(u8, u16, usize);

#[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
usizeable_impl!(u32);

#[cfg(target_pointer_width = "64")]
usizeable_impl!(u64);
