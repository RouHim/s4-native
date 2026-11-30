//! A hasher for the maps keyed by surface, texture and device handles.
//!
//! `RandomState` (SipHash) spends a dozen cycles on a four-byte key that is
//! already a unique integer; the render path looks up several such maps per
//! draw call. Fibonacci multiplication spreads the dense handle values over
//! the table without that cost.

use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
pub struct IdHasher(u64);

impl Hasher for IdHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        // The hot maps use integer keys; this keeps the hasher correct for anything else.
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    #[inline]
    fn write_u32(&mut self, v: u32) {
        self.0 = (v as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    #[inline]
    fn write_u64(&mut self, v: u64) {
        self.0 = v.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    #[inline]
    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }
}

/// A `HashMap` for the integer handles of the DirectDraw/Direct3D objects.
pub type FastMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<IdHasher>>;
