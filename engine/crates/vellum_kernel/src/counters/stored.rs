//! Implements: none. A counter kind as an entry that has one count's room keeps it.

use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use vellum_card::CounterKind;

use crate::fit::{Misfit, fits_number};
use crate::fixed::Full;
use crate::layout::{Layout, Number, UnsignedNumber};

/// A [`CounterKind`] in the room of one count, its index into [`CounterKind::ALL`]: what a memo
/// or a carried fact keeps, whose entry has no second byte for it. A `Small` count holds one
/// byte, so a later kind is [`Full`] there and the game goes on in `Large`. It hashes as the
/// kind does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoredKind<L: Layout> {
    number: L::Count,
    layout: PhantomData<L>,
}

impl<L: Layout> StoredKind<L> {
    /// `kind`, kept.
    ///
    /// # Errors
    ///
    /// If a count of this layout cannot hold the kind's number.
    pub fn new(kind: CounterKind) -> Result<Self, Full> {
        let number = L::Count::try_from_u64(kind as u64).ok_or_else(Full::here)?;
        Ok(StoredKind {
            number,
            layout: PhantomData,
        })
    }

    /// The kind kept.
    #[must_use]
    pub fn get(self) -> CounterKind {
        CounterKind::ALL[self.number.to_usize()]
    }

    pub(crate) fn fits<M: Layout>(self) -> Result<(), Misfit> {
        fits_number::<M::Count>("a stored kind of counter", self.get() as i64)
    }

    pub(crate) fn relayout<M: Layout>(self) -> StoredKind<M> {
        StoredKind::new(self.get()).expect("the layouts' fits checks cover a stored kind")
    }
}

impl<L: Layout> Hash for StoredKind<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.get().hash(h);
    }
}
