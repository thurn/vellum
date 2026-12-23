//! A key for a position, by which a caller that checks many games that share positions checks
//! each position against the references once ([`super::check_references`]).
//!
//! Implements: none. Identifies the positions the reference checks have seen.

use std::hash::Hasher;

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// A hash of all that [`super::check_references`] reads: the state, with the caches its own hash
/// leaves out, and what the table was built from. The check answers alike for positions with one
/// key. Keys last as long as the process, as they hash the addresses of card definitions.
pub fn position_key<L: Layout>(s: &State<L>, t: &GameTable) -> u64 {
    let mut h = Folded(0);
    t.hash_sources(&mut h);
    s.hash_with_caches(&mut h);
    h.finish()
}

/// Hashes a word at a time by a multiplication whose high half is folded into its low half. The
/// standard library's hasher, which resists chosen inputs, cost as much here as the checks it
/// saved.
struct Folded(u64);

impl Folded {
    /// Each step can be undone, so two inputs that differ in one word never share a hash.
    #[inline]
    fn word(&mut self, word: u64) {
        let mixed = (self.0 ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        // The constant keeps a word equal to the hash so far from leaving zero.
        self.0 = (mixed ^ (mixed >> 32)).wrapping_add(0xf39c_c060_5ced_c835);
    }
}

impl Hasher for Folded {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.word(u64::from_le_bytes(word));
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.word(n.into());
    }

    #[inline]
    fn write_u16(&mut self, n: u16) {
        self.word(n.into());
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.word(n.into());
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.word(n);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.word(n as u64);
    }
}
