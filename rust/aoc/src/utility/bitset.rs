use crate::utility::Usizeable;

const ELEMENT_SIZE: usize = usize::BITS as usize;

/// High performance bitset, can take any type that can be converted to a `usize` as a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BitSet<const MAX_KEY: usize, K: Usizeable>
where
    [(); MAX_KEY.div_ceil(ELEMENT_SIZE)]: Sized,
{
    elements: [usize; MAX_KEY.div_ceil(ELEMENT_SIZE)],
}

impl<const MAX_KEY: usize, K: Usizeable> BitSet<MAX_KEY, K>
where
    [(); MAX_KEY.div_ceil(ELEMENT_SIZE)]: Sized,
{
    const EMPTY: Self = Self { elements: [0; _] };

    pub const fn new() -> Self {
        Self::EMPTY
    }

    #[inline(always)]
    fn locate(&self, key: K) -> (usize, usize) {
        let key = key.as_usize();
        let bit = key % ELEMENT_SIZE;
        let element = (key - bit) / ELEMENT_SIZE;
        (element, bit)
    }

    #[inline(always)]
    pub fn insert(&mut self, key: K) -> bool {
        let (element, bit) = self.locate(key);
        let mask = 1 << bit;
        let was_not_set = self.elements[element] & mask == 0;
        self.elements[element] |= mask;
        was_not_set
    }

    #[inline(always)]
    pub fn remove(&mut self, key: K) -> bool {
        let (element, bit) = self.locate(key);
        let mask = 1 << bit;
        let was_set = self.elements[element] & mask != 0;
        self.elements[element] &= !mask;
        was_set
    }

    #[inline(always)]
    pub fn contains(&self, key: K) -> bool {
        let (element, bit) = self.locate(key);
        let mask = 1 << bit;
        self.elements[element] & mask != 0
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.elements
            .iter()
            .map(|element| element.count_ones() as usize)
            .sum::<usize>()
    }

    #[must_use]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.elements == Self::EMPTY.elements
    }

    pub fn iter(self) -> impl Iterator<Item = K> {
        let words = self.elements;
        let last_word = MAX_KEY / ELEMENT_SIZE;
        let mut word = 0;
        let mut bits = words[word];

        std::iter::from_fn(move || {
            while bits == 0 {
                if word >= last_word {
                    return None;
                }

                word += 1;
                bits = words[word];
            }

            let column = word * ELEMENT_SIZE + bits.trailing_zeros() as usize;
            bits &= bits - 1;
            Some(K::from_usize(column))
        })
    }
}

impl<const MAX_KEY: usize, K: Usizeable> Default for BitSet<MAX_KEY, K>
where
    [(); MAX_KEY.div_ceil(ELEMENT_SIZE)]: Sized,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<const MAX_KEY: usize, K: Usizeable> IntoIterator for BitSet<MAX_KEY, K>
where
    [(); MAX_KEY.div_ceil(ELEMENT_SIZE)]: Sized,
{
    type Item = K;
    type IntoIter = impl Iterator<Item = K>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<const MAX_KEY: usize, K: Usizeable> IntoIterator for &BitSet<MAX_KEY, K>
where
    [(); MAX_KEY.div_ceil(ELEMENT_SIZE)]: Sized,
{
    type Item = K;
    type IntoIter = impl Iterator<Item = K>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
