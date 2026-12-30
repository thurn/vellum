//! The "left" and "right" piles that defending creatures are divided into for a combat, and the
//! labels of the attackers that only those piles may block, in the memo store.
//!
//! Each resolution that divides creatures has a number of its own, so that two effects of one
//! combat, whether of two permanents or of a copied ability, keep separate piles.
//!
//! Implements: none. Keeps the labels that a resolving ability gives until the combat ends.

use vellum_card::PileSide;

use super::{Kinds, Memo};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

/// The label of one object in one division: the pile a creature was put into, and by whom, or the
/// label chosen for an attacker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PileMark {
    /// The division's number, from 1, among those whose labels last.
    division: u8,
    /// Bit 0 the side, bit 1 whether it is an attacker's label, and from bit 2 the seat of the
    /// player who controlled the creature as it was put into the pile, 0 for an attacker.
    label: u8,
}

impl PileMark {
    const RIGHT: u8 = 1;
    const ATTACKER: u8 = 1 << 1;
    const SEAT_SHIFT: u32 = 2;

    /// A creature that `player` puts into the pile labelled `side`.
    pub(crate) const fn in_pile(division: u8, side: PileSide, player: Seat) -> PileMark {
        PileMark {
            division,
            label: side as u8 | player.get() << Self::SEAT_SHIFT,
        }
    }

    /// An attacker for which `side` was chosen.
    pub(crate) const fn attacker(division: u8, side: PileSide) -> PileMark {
        PileMark {
            division,
            label: side as u8 | Self::ATTACKER,
        }
    }

    fn side(self) -> PileSide {
        if self.label & Self::RIGHT == 0 {
            PileSide::Left
        } else {
            PileSide::Right
        }
    }

    const fn is_attacker(self) -> bool {
        self.label & Self::ATTACKER != 0
    }

    /// Whether both say the same kind of thing of one division, of which an object has one.
    pub(super) const fn replaces(self, other: PileMark) -> bool {
        self.division == other.division && self.is_attacker() == other.is_attacker()
    }
}

impl<L: Layout> State<L> {
    /// Each object with a label and its label. With no memo of combat bands, recent attacks or
    /// labels in the game, which share a bit of [`Kinds`], one AND.
    fn pile_marks(&self) -> impl Iterator<Item = (L::Slot, PileMark)> + '_ {
        (self.memos.of(Kinds::COMBAT_BAND).iter()).filter_map(|e| {
            if let Memo::LeftRight(mark) = e.memo {
                Some((e.slot, mark))
            } else {
                None
            }
        })
    }

    /// Whether `mark`, on the creature in `slot`, still puts it in a pile: a creature that another
    /// player controls now is in none of that player's piles. Back under the first player's control,
    /// the same object is in the pile it was put into.
    fn still_in_pile(&self, slot: L::Slot, mark: PileMark) -> bool {
        !mark.is_attacker() && mark.label >> PileMark::SEAT_SHIFT == self.controller(slot).get()
    }

    /// The labels of the piles the creature in `slot` is in, the oldest first: several where
    /// several effects divided the creatures of this combat.
    #[cold]
    #[inline(never)]
    pub fn piles_of(&self, slot: L::Slot) -> Vec<PileSide> {
        (self.pile_marks())
            .filter(|&(of, mark)| of == slot && self.still_in_pile(slot, mark))
            .map(|(_, mark)| mark.side())
            .collect()
    }

    /// The labels chosen for the attacker in `slot`, the oldest first.
    #[cold]
    #[inline(never)]
    pub fn attack_labels(&self, slot: L::Slot) -> Vec<PileSide> {
        (self.pile_marks())
            .filter(|&(of, mark)| of == slot && mark.is_attacker())
            .map(|(_, mark)| mark.side())
            .collect()
    }

    /// Whether a label of `attacker` names a pile that `blocker` is not in: "can't be blocked this
    /// combat except by ... creatures in a pile with the chosen label". Each division is asked by
    /// itself, and an attacker with no label refuses nobody.
    #[cold]
    #[inline(never)]
    pub fn label_refuses(&self, attacker: L::Slot, blocker: L::Slot) -> bool {
        (self.pile_marks())
            .filter(|&(of, mark)| of == attacker && mark.is_attacker())
            .any(|(_, label)| {
                !self.pile_marks().any(|(of, mark)| {
                    of == blocker
                        && mark.division == label.division
                        && mark.side() == label.side()
                        && self.still_in_pile(blocker, mark)
                })
            })
    }

    /// The creatures in the pile of `player` labelled `side` that the division numbered `division`
    /// made.
    #[cold]
    #[inline(never)]
    pub fn left_right_pile(&self, division: u8, player: Seat, side: PileSide) -> Bitboard<L::Slot> {
        (self.pile_marks())
            .filter(|&(_, mark)| mark == PileMark::in_pile(division, side, player))
            .filter(|&(slot, mark)| self.still_in_pile(slot, mark))
            .map(|(slot, _)| slot)
            .collect()
    }

    /// The number of the newest division whose labels last, or 0 with none.
    #[cold]
    #[inline(never)]
    pub fn newest_division(&self) -> u8 {
        (self.pile_marks())
            .map(|(_, mark)| mark.division)
            .max()
            .unwrap_or(0)
    }

    /// Whether a player put a creature into a pile of the division numbered `division`.
    #[cold]
    #[inline(never)]
    pub fn was_divided(&self, division: u8) -> bool {
        (self.pile_marks()).any(|(_, mark)| mark.division == division && !mark.is_attacker())
    }

    /// Whether an attacker has a label of the division numbered `division`.
    #[cold]
    #[inline(never)]
    pub fn division_labels_attackers(&self, division: u8) -> bool {
        (self.pile_marks()).any(|(_, mark)| mark.division == division && mark.is_attacker())
    }

    /// Whether the attacker in `slot` has a label of the division numbered `division`.
    #[cold]
    #[inline(never)]
    pub fn has_label_of(&self, slot: L::Slot, division: u8) -> bool {
        (self.pile_marks())
            .any(|(of, mark)| of == slot && mark.division == division && mark.is_attacker())
    }

    /// Puts the creature in `slot` into its controller's pile labelled `side`.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn put_in_pile(&mut self, slot: L::Slot, division: u8, side: PileSide) -> Result<(), Full> {
        let mark = PileMark::in_pile(division, side, self.controller(slot));
        self.remember(slot, Memo::LeftRight(mark))
    }

    /// Gives the attacker in `slot` the label `side`.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn label_attacker(
        &mut self,
        slot: L::Slot,
        division: u8,
        side: PileSide,
    ) -> Result<(), Full> {
        self.remember(slot, Memo::LeftRight(PileMark::attacker(division, side)))
    }

    /// Ends the piles of every division that labels no attacker now, because its attackers have all
    /// left the battlefield: they restrict no block any more.
    #[cold]
    #[inline(never)]
    pub fn forget_unlabelled_divisions(&mut self) {
        let read: Vec<u8> = (self.pile_marks())
            .filter_map(|(_, mark)| mark.is_attacker().then_some(mark.division))
            .collect();
        let done = self
            .memos
            .end(|e| !matches!(e.memo, Memo::LeftRight(mark) if !read.contains(&mark.division)));
        self.settle_ended(done);
    }
}
