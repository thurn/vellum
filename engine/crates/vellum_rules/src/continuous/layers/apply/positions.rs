//! A set of positions on the battlefield, which the layers visit in battlefield order.
//!
//! Implements: none. Stores the positions of the permanents a change applies to.

/// A set of battlefield positions below [`Positions::MAX`], read lowest first.
#[derive(Default)]
pub(super) struct Positions([u64; 4]);

impl Positions {
    pub(super) const MAX: usize = 256;

    pub(super) fn insert(&mut self, i: usize) {
        self.0[i >> 6] |= 1 << (i & 63);
    }
}

impl Iterator for Positions {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let (w, word) = self
            .0
            .iter_mut()
            .enumerate()
            .find(|(_, word)| **word != 0)?;
        let bit = word.trailing_zeros() as usize;
        *word &= *word - 1;
        Some(w * 64 + bit)
    }
}
