use std::{
    cell::Cell,
    cmp::Ordering,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher},
    mem::ManuallyDrop,
    mem::MaybeUninit,
    panic::{AssertUnwindSafe, catch_unwind},
};

use crate::utility::True;

use super::{LenTypeBigEnough, MicroVec};

type V = MicroVec<u8, 4, u8>;

fn panics(f: impl FnOnce()) {
    assert!(catch_unwind(AssertUnwindSafe(f)).is_err());
}

// Compare every legal insert/remove transition, including the state after each edit.
fn edits<const N: usize>(v: MicroVec<u8, N, u8>, model: Vec<u8>, depth: u8)
where
    LenTypeBigEnough<N, u8>: True,
{
    assert_eq!(v.as_slice(), model);
    assert_eq!(v.len(), model.len());
    assert_eq!(v.is_empty(), model.is_empty());
    assert_eq!(v.is_full(), model.len() == N);
    if depth == 0 {
        return;
    }
    for i in 0..model.len() {
        let (mut v, mut m) = (v, model.clone());
        assert_eq!(v.remove(i), m.remove(i));
        edits(v, m, depth - 1);
    }
    if model.len() < N {
        for i in 0..=model.len() {
            let (mut v, mut m) = (v, model.clone());
            v.insert(i, depth);
            m.insert(i, depth);
            edits(v, m, depth - 1);
        }
    }
}

// A non-allocating drop probe so the no-drop policy itself can be tested under Miri.
// Neighbouring even/odd IDs compare equal but remain distinguishable after dedup.
struct Probe<'a>(u8, &'a Cell<usize>);
const BOMB: u8 = 255;

impl Drop for Probe<'_> {
    fn drop(&mut self) {
        self.1.set(self.1.get() + 1);
    }
}

impl Clone for Probe<'_> {
    fn clone(&self) -> Self {
        assert_ne!(self.0, BOMB);
        Self(self.0, self.1)
    }
}

impl PartialEq for Probe<'_> {
    fn eq(&self, other: &Self) -> bool {
        assert!(self.0 != BOMB && other.0 != BOMB);
        self.0 / 2 == other.0 / 2
    }
}

fn probes<'a>(drops: &'a Cell<usize>, ids: &[u8]) -> MicroVec<Probe<'a>, 5, u8> {
    ids.iter().map(|&id| Probe(id, drops)).collect()
}

#[test]
fn clone_panic() {
    let drops = Cell::new(0);
    let v = probes(&drops, &[0, 1, BOMB, 3]);
    panics(|| {
        let _ = v.clone();
    });
    assert_eq!(drops.get(), 2); // Only the two completed clones were dropped.
    assert!(v.into_iter().map(|p| p.0).eq([0, 1, BOMB, 3]));
    assert_eq!(drops.get(), 6);
}

#[test]
fn dedup_panic() {
    let drops = Cell::new(0);
    let mut v = probes(&drops, &[0, 1, 2, 3, BOMB]);
    panics(|| v.dedup());
    assert_eq!(v.pop().unwrap().0, BOMB);
    v.dedup();
    assert!(v.into_iter().map(|p| p.0).eq([0, 2]));
    assert_eq!(drops.get(), 3);
}

#[test]
fn no_drop() {
    let drops = Cell::new(0);

    {
        let mut v = probes(&drops, &[0, 1, 2, 3]);
        v.dedup();
        assert!(v.iter().map(|p| p.0).eq([0, 2]));
        v.clear();
        v.push(Probe(4, &drops));
    }

    assert_eq!(drops.get(), 0);
}

#[test]
fn partial_iter() {
    let drops = Cell::new(0);

    let first = {
        let mut it = probes(&drops, &[0, 1, 2]).into_iter();
        it.next().unwrap()
    };

    assert_eq!(drops.get(), 0);
    drop(first);
    assert_eq!(drops.get(), 1);
}

#[test]
fn count() {
    let drops = Cell::new(0);
    let mut it = probes(&drops, &[0, 1, 2]).into_iter();
    drop(it.next().unwrap());
    assert_eq!(it.count(), 2);
    assert_eq!(drops.get(), 1);
}

#[test]
fn model() {
    edits(MicroVec::<_, 0, u8>::new(), vec![], 3);
    edits(MicroVec::<_, 1, u8>::new(), vec![], 3);
    edits(V::from([10, 20, 30, 40]), vec![10, 20, 30, 40], 3);
}

#[test]
fn zero() {
    let mut v = MicroVec::<u8, 0, usize>::from([]);
    assert_eq!(v.capacity(), 0);
    assert_eq!(v.pop(), None);
    assert_eq!(v.try_remove(0), None);
    panics(|| v.push(1));
    panics(|| v.insert(0, 1));
    assert_eq!(v.into_iter().next(), None);
}

#[test]
fn max_len() {
    let mut v: MicroVec<_, 255, u8> = (0..u8::MAX).collect();
    assert!(v.is_full());
    panics(|| v.push(255));
    assert_eq!(v.pop(), Some(254));
    v.push(255);
    assert_eq!(v.remove(254), 255);
}

#[test]
fn bounds() {
    let mut v = V::from([10, 20]);

    for i in [v.len(), usize::MAX] {
        assert_eq!(v.get(i), None);
        assert_eq!(v.get_mut(i), None);
        assert_eq!(v.try_remove(i), None);

        panics(|| {
            v.remove(i);
        });
        panics(|| {
            v[i] = 0;
        });
    }

    panics(|| v.insert(3, 0));
    assert_eq!(v.as_slice(), &[10, 20]);
}

#[test]
fn overflow() {
    let mut v = V::from([1, 2, 3, 4]);
    panics(|| v.insert(0, 5));
    panics(|| v.push(5));
    panics(|| {
        let _: V = (0..5).collect();
    });
    assert_eq!(v.as_slice(), &[1, 2, 3, 4]);
}

#[test]
fn reuse() {
    let mut v = V::default();
    v.push(1);
    v.clear();
    assert!(v.as_slice().is_empty());
    v.push(2);
    assert_eq!(v.try_remove(0), Some(2));
    assert_eq!(v.pop(), None);
}

#[test]
fn slices() {
    let mut v = V::from([2, 3, 1]);
    *v.get_mut(0).unwrap() = 4;
    assert_eq!(v.get(0), Some(&4));
    v.as_mut_slice().swap(0, 2);
    v[1..].reverse();
    assert_eq!(&v[..], &[1, 4, 3]);
}

#[test]
fn raw_parts() {
    let slots = [MaybeUninit::new(7), MaybeUninit::uninit()];

    // SAFETY: only slot 0 is exposed; slot 1 is written before growing the length.
    unsafe {
        let mut v = MicroVec::<u8, 2, u8>::from_raw_parts(slots, 1);
        assert_eq!(v.as_slice(), &[7]);
        v.mut_ptr_to(1).write(9);
        v.set_len(2);
        assert_eq!(*v.ptr_to(1), 9);
        v.set_len(1);
        assert_eq!(v.as_slice(), &[7]);
    }
}

#[test]
fn pointers() {
    let mut v = V::from([1, 2]);

    // SAFETY: the one-past pointers are formed but never dereferenced.
    unsafe {
        assert_eq!(v.ptr_to(4), v.as_ptr().add(4));
        assert_eq!(v.mut_ptr_to(4), v.as_mut_ptr().add(4));
        *v.as_mut_ptr() = 3;
        assert_eq!(*v.as_ptr(), 3);
    }
}

#[test]
fn unchecked() {
    let mut v = V::new();

    // SAFETY: both inserts have spare capacity; reads and removals address live slots.
    unsafe {
        v.push_unchecked(2);
        v.insert_unchecked(0, 1);
        *v.get_mut_unchecked(1) = 3;
        assert_eq!(*v.get_unchecked(0), 1);
        assert_eq!(v.remove_unchecked(0), 1);
        assert_eq!(v.pop_unchecked(), 3);
    }

    assert!(v.is_empty());
}

#[test]
fn const_edits() {
    const VALUE: V = {
        let mut v = microvec!({ V::new() } => [1, 2]);
        v.insert(1, 3);
        assert!(v.remove(0) == 1);
        v.as_mut_slice()[1] = 4;
        v
    };

    assert_eq!(VALUE.as_slice(), &[3, 4]);
}

#[test]
fn zst() {
    #[repr(align(64))]
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Z;

    let mut v = MicroVec::<_, 3, u8>::from([Z, Z]);
    v.insert(1, Z);
    assert!(v.as_ptr().is_aligned());
    assert_eq!(v.remove(0), Z);
    v.dedup();
    assert_eq!(v.into_iter().collect::<Vec<_>>(), [Z]);
}

#[test]
fn runs() {
    for len in 0..=5 {
        for mask in 0..(1 << len) {
            let mut expected: Vec<u8> = (0..len).map(|i| (mask >> i) & 1).collect();
            let mut v: MicroVec<_, 5, u8> = expected.iter().copied().collect();
            expected.dedup();
            v.dedup();
            assert_eq!(v.as_slice(), expected);
        }
    }
}

#[test]
fn iter() {
    let mut it = V::from([1, 2, 3]).into_iter();

    for n in [3, 2, 1] {
        assert_eq!(it.len(), n);
        assert_eq!(it.size_hint(), (n, Some(n)));
        assert_eq!(it.next(), Some((4 - n) as u8));
    }

    assert_eq!(it.size_hint(), (0, Some(0)));
    assert_eq!(it.next(), None);
    assert_eq!(it.next(), None);
}

#[test]
fn borrowed() {
    let mut v = V::from([1, 2]);

    for x in &mut v {
        *x += 4;
    }

    assert!((&v).into_iter().copied().eq([5, 6]));
    let mut b = Box::new(v);
    b[..].reverse();

    for x in &mut b {
        *x += 1;
    }

    assert!((&b).into_iter().copied().eq([7, 6]));
    assert_eq!(b[1], 6);
}

#[test]
fn traits() {
    let v = V::from([1, 2]);
    let mut copy = v;
    copy.push(99);
    assert_eq!(v.cmp(&copy), Ordering::Less);
    copy.pop();
    assert_eq!(v, copy);
    assert_eq!(format!("{copy:?}"), "[1, 2]");
    let hash = BuildHasherDefault::<DefaultHasher>::default();
    assert_eq!(hash.hash_one(copy), hash.hash_one(&[1u8, 2][..]));
}

#[test]
fn unordered() {
    let v = MicroVec::<_, 1, u8>::from([f32::NAN]);
    assert_ne!(v, v);
    assert_eq!(v.partial_cmp(&v), None);
}

#[test]
fn macros() {
    let v = microvec!({ V::from([1]) } => [2, 3]);
    assert_eq!(v.as_slice(), &[1, 2, 3]);
    assert_eq!(v, microvec!(V => [1, 2, 3]));
    assert_eq!(microvec!(V => [7; 4]).as_slice(), &[7; 4]);
    assert!(microvec!(V => []).is_empty());
}

#[test]
fn repeat() {
    let calls = Cell::new(0);

    let next = || {
        calls.set(calls.get() + 1);
        calls.get()
    };

    let v = microvec!({ V::from([9]) } => [next(); 3]);
    assert_eq!(v.as_slice(), &[9, 1, 2, 3]);
    let zero = 0;
    assert!(microvec!({ V::new() } => [next(); zero]).is_empty());
    assert_eq!(microvec!(V => [next(); 2]).as_slice(), &[4, 4]);
    assert_eq!(calls.get(), 4);
}

#[test]
fn moves() {
    let mut v: MicroVec<_, 4, u8> = [1, 3, 4].map(Box::new).into_iter().collect();
    v.insert(1, Box::new(2));
    assert_eq!(*v.remove(0), 1);
    assert_eq!(v.into_iter().map(|x| *x).collect::<Vec<_>>(), [2, 3, 4]);
}

#[test]
fn clone_owner() {
    let mut v = MicroVec::<_, 2, u8>::new();
    v.push(ManuallyDrop::new(Box::new(7)));
    let mut copy = v.clone();
    assert!(!std::ptr::eq(&**v[0], &**copy[0]));
    **copy[0] = 8;
    assert_eq!(*ManuallyDrop::into_inner(v.pop().unwrap()), 7);
    assert_eq!(*ManuallyDrop::into_inner(copy.pop().unwrap()), 8);
}

#[test]
fn clone_calls() {
    struct Tick<'a>(&'a Cell<usize>);

    impl Clone for Tick<'_> {
        fn clone(&self) -> Self {
            self.0.set(self.0.get() + 1);
            Self(self.0)
        }
    }

    let calls = Cell::new(0);
    let mut v = MicroVec::<_, 4, u8>::new();
    assert!(v.clone().is_empty());
    v.push(Tick(&calls));
    v.push(Tick(&calls));
    assert_eq!(v.clone().len(), 2);
    assert_eq!(calls.get(), 2);
}
