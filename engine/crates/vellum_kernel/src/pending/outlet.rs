//! The permanents chosen so far for the cost of an outlet mana ability.
//!
//! Implements: none. Stores the answers given while an outlet's cost is paid.

use crate::bitboard::Bitboard;
use crate::layout::Layout;

/// The most permanents an outlet mana ability's cost takes ([`crate::table::outlet_part`]):
/// Heritage Druid taps three.
pub const MOST_OUTLET_PAID: u8 = 3;

/// The permanents chosen so far for an outlet's cost, at most [`MOST_OUTLET_PAID`]. A list and
/// not a bitboard, since a [`crate::pending::Casting`] has no room for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OutletPaid<L: Layout>([Option<L::Slot>; MOST_OUTLET_PAID as usize]);

impl<L: Layout> OutletPaid<L> {
    pub const NONE: Self = Self([None; MOST_OUTLET_PAID as usize]);

    /// These permanents, which are at most [`MOST_OUTLET_PAID`].
    pub fn of(slots: Bitboard<L::Slot>) -> Self {
        let mut paid = Self::NONE;
        let mut slots = slots.sorted(|slot| slot).into_iter();
        for place in &mut paid.0 {
            *place = slots.next();
        }
        assert!(slots.next().is_none(), "an outlet takes few permanents");
        paid
    }

    pub fn slots(self) -> Bitboard<L::Slot> {
        self.0.into_iter().flatten().collect()
    }

    /// The same permanents in another layout, each renamed by `slot`.
    pub(crate) fn map<M: Layout>(self, slot: impl Fn(L::Slot) -> M::Slot) -> OutletPaid<M> {
        OutletPaid(self.0.map(|one| one.map(&slot)))
    }
}
