//! What the store holds about the doors of a Room: the doors it has unlocked itself while it is a
//! copy, and the uses of its abilities by their index.
//! Implements: none. Stores designations and indexes that `crate::mutate` works out.

use vellum_card::FaceIx;

use super::{AbilityKey, Kinds, Layout, Memo, Memos, Queue, State};
use crate::store::Ended;

impl<L: Layout> State<L> {
    /// The physical face under a copy effect, if the permanent can turn over.
    pub fn face_under_copy(&self, slot: L::Slot) -> Option<FaceIx> {
        self.memos.find(Kinds::REALLY, slot, |memo| {
            if let Memo::FaceUnderCopy(face) = memo {
                Some(face)
            } else {
                None
            }
        })
    }

    /// The face of the Room that the permanent in `slot` is under a copy effect ([`Memo::Doors`]).
    #[inline]
    pub(crate) fn doors_under(&self, slot: L::Slot) -> Option<FaceIx> {
        self.memos.find(Kinds::REALLY, slot, |memo| {
            if let Memo::Doors(face) = memo {
                Some(face)
            } else {
                None
            }
        })
    }
}

impl<L: Layout> Memos<L> {
    /// Turn the card over without changing what it copies (see CR 701.27c).
    pub(crate) fn turn_under_copy(&mut self, slot: L::Slot, to: FaceIx) -> bool {
        for entry in self.entries.as_mut_slice() {
            if entry.slot == slot && matches!(entry.memo, Memo::FaceUnderCopy(_)) {
                entry.memo = Memo::FaceUnderCopy(to);
                return true;
            }
        }
        false
    }

    /// Has the Room that the permanent in `slot` is under a copy effect, if it is one, take the
    /// face `up`.
    pub(crate) fn change_doors(&mut self, slot: L::Slot, up: FaceIx) {
        for e in self.entries.as_mut_slice() {
            if e.slot == slot && matches!(e.memo, Memo::Doors(_)) {
                e.memo = Memo::Doors(up);
            }
        }
    }

    /// Gives each memo of the permanent in `slot` that names one of its own abilities the index
    /// `moved` says the ability has now, and ends one whose ability it has no more.
    pub(crate) fn move_abilities(
        &mut self,
        slot: L::Slot,
        moved: impl Fn(u8) -> Option<u8>,
    ) -> Ended {
        let ended = self.end(|e| {
            e.slot != slot || own_ability(e.memo).is_none_or(|index| moved(index).is_some())
        });
        for e in self.entries.as_mut_slice() {
            if e.slot == slot
                && let Some(to) = own_ability(e.memo).and_then(&moved)
            {
                e.memo = naming(e.memo, to);
            }
        }
        ended
    }
}

/// The index of the permanent's own ability that `memo` names, if it names one.
fn own_ability<L: Layout>(memo: Memo<L>) -> Option<u8> {
    let number = if let Memo::AbilityUsedThisTurn(key) | Memo::AbilityUsedOnce(key) = memo {
        key.own()?
    } else if let Memo::Resolutions(ability, _)
    | Memo::ModeChosen { ability, .. }
    | Memo::ModeChosenThisTurn { ability, .. } = memo
    {
        ability
    } else {
        return None;
    };
    // The numbers above are those of casting options and grants
    // ([`crate::state::TriggeredAbility::number`]), which no door changes.
    (number < OWN_ABILITIES).then_some(number)
}

/// `memo`, which names one of the permanent's own abilities, naming the one at `index`.
fn naming<L: Layout>(memo: Memo<L>, index: u8) -> Memo<L> {
    if let Memo::AbilityUsedThisTurn(_) = memo {
        Memo::AbilityUsedThisTurn(AbilityKey::numbered(index))
    } else if let Memo::AbilityUsedOnce(_) = memo {
        Memo::AbilityUsedOnce(AbilityKey::numbered(index))
    } else if let Memo::Resolutions(_, count) = memo {
        Memo::Resolutions(index, count)
    } else if let Memo::ModeChosen { mode, .. } = memo {
        Memo::ModeChosen {
            ability: index,
            mode,
        }
    } else if let Memo::ModeChosenThisTurn { mode, .. } = memo {
        Memo::ModeChosenThisTurn {
            ability: index,
            mode,
        }
    } else {
        memo
    }
}

/// The most abilities a face lists (see [`crate::state::TriggeredAbility`]).
const OWN_ABILITIES: u8 = 64;
