pub const trait Usizeable: Copy {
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
        const impl Usizeable for $t {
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

usizeable_impl!(u8, u16, u32, u64, usize);
