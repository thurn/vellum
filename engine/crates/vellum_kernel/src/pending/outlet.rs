//! What is chosen so far as an outlet mana ability is activated: the objects its cost takes, and
//! the first colors of one that adds mana "in any combination of colors".
//!
//! Implements: none. Stores the answers given while an outlet is activated.

use vellum_card::ManaColor;

use crate::bitboard::Bitboard;
use crate::layout::Layout;

/// The most objects an outlet mana ability's cost takes ([`crate::table::outlet_part`]):
/// Heritage Druid taps three, and forage exiles three cards.
pub const MOST_OUTLET_PAID: u8 = 3;

/// The most cards an outlet that collects evidence exiles at once. Evidence takes "any number of
/// cards" (see CR 701.59a), and a [`crate::pending::Casting`] has room for the names of this many:
/// a player who has chosen them all ends the choice there, having reached the evidence asked for,
/// which is at most this ([`crate::table::outlet_part`]).
pub const MOST_OUTLET_CARDS: u8 = 8;

/// The most colors chosen apart for the mana of one activation of an outlet: Orcish Lumberjack adds
/// "three mana in any combination of {R} and/or {G}".
pub const MOST_OUTLET_COLORS: u8 = 3;

/// The colors chosen so far of an outlet that asks for several, while another is still to choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FirstColors([Option<ManaColor>; MOST_OUTLET_COLORS as usize - 1]);

impl FirstColors {
    pub const NONE: FirstColors = FirstColors([None; MOST_OUTLET_COLORS as usize - 1]);

    /// The colors, in the order chosen.
    pub fn iter(self) -> impl Iterator<Item = ManaColor> {
        self.0.into_iter().flatten()
    }

    pub fn count(self) -> usize {
        self.iter().count()
    }

    /// The same colors and then `color`.
    ///
    /// # Panics
    ///
    /// If only the last color was still to choose.
    #[must_use]
    pub fn with(mut self, color: ManaColor) -> Self {
        let place = (self.0.iter_mut().find(|place| place.is_none()))
            .expect("the last color is never kept");
        *place = Some(color);
        self
    }
}

/// The objects chosen so far for an outlet's cost, at most [`MOST_OUTLET_CARDS`], and the first
/// colors chosen of an outlet that adds several. A list and not a bitboard, since a
/// [`crate::pending::Casting`] has no room for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutletPaid<L: Layout> {
    slots: [Option<L::Slot>; MOST_OUTLET_CARDS as usize],
    /// The first colors, once they are chosen and another is still to choose.
    pub first: FirstColors,
    /// The player has ended the choice of cards that collect evidence.
    pub ended: bool,
}

/// Hashes the first [`MOST_OUTLET_PAID`] objects alone where there are no more and no first color
/// is chosen, as every outlet of one color that takes a number of objects does.
impl<L: Layout> std::hash::Hash for OutletPaid<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let (counted, more) = self.slots.split_at(usize::from(MOST_OUTLET_PAID));
        counted.hash(h);
        if more.iter().any(Option::is_some) || self.ended {
            (more, self.ended).hash(h);
        }
        for first in self.first.iter() {
            first.hash(h);
        }
    }
}

impl<L: Layout> OutletPaid<L> {
    /// These objects, which are at most [`MOST_OUTLET_CARDS`].
    pub fn of(slots: Bitboard<L::Slot>) -> Self {
        let mut paid = [None; MOST_OUTLET_CARDS as usize];
        let mut slots = slots.sorted(|slot| slot).into_iter();
        for place in &mut paid {
            *place = slots.next();
        }
        assert!(slots.next().is_none(), "an outlet takes few objects");
        Self {
            slots: paid,
            first: FirstColors::NONE,
            ended: false,
        }
    }

    /// The same objects, the choice of them `ended` by the player.
    #[must_use]
    pub fn ending(self, ended: bool) -> Self {
        Self { ended, ..self }
    }

    /// The same objects with `first` as the first colors chosen.
    #[must_use]
    pub fn after(self, first: FirstColors) -> Self {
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
            ended: self.ended,
        }
    }
}
