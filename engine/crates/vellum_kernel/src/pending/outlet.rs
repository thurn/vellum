//! What is chosen so far as an outlet mana ability is activated: the objects its cost takes, and
//! the first of the two colors of one that adds "two mana in any combination of colors".
//!
//! Implements: none. Stores the answers given while an outlet is activated.

use vellum_card::ManaColor;

use crate::bitboard::Bitboard;
use crate::layout::Layout;

/// The most objects an outlet mana ability's cost takes ([`crate::table::outlet_part`]):
/// Heritage Druid taps three, and forage exiles three cards.
pub const MOST_OUTLET_PAID: u8 = 3;

/// The objects chosen so far for an outlet's cost, at most [`MOST_OUTLET_PAID`], and the first
/// color chosen of an outlet that adds two. A list and not a bitboard, since a
/// [`crate::pending::Casting`] has no room for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutletPaid<L: Layout> {
    slots: [Option<L::Slot>; MOST_OUTLET_PAID as usize],
    /// The first color, once it is chosen and a second is still to choose.
    pub first: Option<ManaColor>,
}

/// Hashes the objects alone where no first color is chosen, as every outlet of one color does.
impl<L: Layout> std::hash::Hash for OutletPaid<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.slots.hash(h);
        if let Some(first) = self.first {
            first.hash(h);
        }
    }
}

impl<L: Layout> OutletPaid<L> {
    /// These objects, which are at most [`MOST_OUTLET_PAID`].
    pub fn of(slots: Bitboard<L::Slot>) -> Self {
        let mut paid = [None; MOST_OUTLET_PAID as usize];
        let mut slots = slots.sorted(|slot| slot).into_iter();
        for place in &mut paid {
            *place = slots.next();
        }
        assert!(slots.next().is_none(), "an outlet takes few objects");
        Self {
            slots: paid,
            first: None,
        }
    }

    /// The same objects with `first` as the first color chosen.
    #[must_use]
    pub fn after(self, first: Option<ManaColor>) -> Self {
        Self { first, ..self }
    }

    pub fn slots(self) -> Bitboard<L::Slot> {
        self.slots.into_iter().flatten().collect()
    }

    /// The same objects in another layout, each renamed by `slot`.
    pub(crate) fn map<M: Layout>(self, slot: impl Fn(L::Slot) -> M::Slot) -> OutletPaid<M> {
        OutletPaid {
            slots: self.slots.map(|one| one.map(&slot)),
            first: self.first,
        }
    }
}
