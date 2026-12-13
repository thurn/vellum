//! Ability uses, and graveyard casting permissions that expire when the turn ends.
//! Implements: none. Stores which permanents used such a permission for the rules to read.

use std::hash::{Hash, Hasher};

use vellum_card::ObjectAbility;

use super::{Kinds, Layout, Memo, State};

/// The ability of a permanent that a use memo ([`Memo::AbilityUsedThisTurn`],
/// [`Memo::AbilityUsedOnce`]) names, in two bytes of alignment 1, so an entry of the store
/// stays 4 bytes. It tells apart every kind of [`ObjectAbility`]: an own ability, one granted
/// by another object, one of a card under a merged permanent and one lent from another card
/// can each be at the same index, and each has its own activation limit (see [CR 602.5b]):
/// "If an activated ability has a restriction on its use ... the restriction continues to
/// apply to that object even if its controller changes."
///
/// The first byte says the kind and the second the index. An own ability is kind 0 and its
/// index, and hashes as that index alone, as before other kinds were told apart.
///
/// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbilityKey {
    kind: u8,
    index: u8,
}

impl AbilityKey {
    /// The kind byte of an ability granted by another object.
    const GRANTED: u8 = 1;
    /// The kind bit of an ability of a card under a merged permanent; its place in the pile
    /// takes the low six bits.
    const MERGED: u8 = 0x40;
    /// The kind bit of a lent ability; its row in the table of grants takes the low seven
    /// bits.
    const LENT: u8 = 0x80;

    /// The key of an ability that a stack entry or a trigger names by the byte its face gives
    /// it: an own ability's index, or 128 more than a grant's ([`vellum_card::FaceAbility::number`]). It
    /// is the key of the own ability at that index.
    pub const fn numbered(number: u8) -> AbilityKey {
        AbilityKey {
            kind: 0,
            index: number,
        }
    }

    /// The key of an ability of an object, as a decision to activate it names it.
    pub const fn of(ability: ObjectAbility) -> AbilityKey {
        let (kind, index) = match ability {
            ObjectAbility::Own(i) => (0, i.get()),
            ObjectAbility::Granted(k) => (Self::GRANTED, k),
            ObjectAbility::Merged(place, i) => {
                debug_assert!(place < Self::MERGED, "a pile of at most 64 cards");
                (Self::MERGED | (place & (Self::MERGED - 1)), i.get())
            }
            ObjectAbility::Lent(row, k) => {
                debug_assert!(row < Self::LENT, "at most 128 rows of lent abilities");
                (Self::LENT | (row & (Self::LENT - 1)), k)
            }
        };
        AbilityKey { kind, index }
    }
}

/// An own ability hashes as its index byte alone, as the memo's `u8` did, so the hash of a
/// game with no granted, merged or lent limit is unchanged.
impl Hash for AbilityKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        if self.kind != 0 {
            self.kind.hash(state);
        }
        self.index.hash(state);
    }
}

impl<L: Layout> State<L> {
    /// Whether the permanent in `slot` has used its permission to cast a spell from a
    /// graveyard this turn ([`Memo::CastFromGraveyard`]). In a game where no permanent has,
    /// one AND.
    #[inline]
    pub fn cast_from_graveyard_this_turn(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::CastFromGraveyard)
    }

    /// Whether this ability of the permanent has been used this turn.
    pub fn ability_used_this_turn(&self, slot: L::Slot, ability: AbilityKey) -> bool {
        self.memos.has(
            Kinds::USED_THIS_TURN,
            slot,
            Memo::AbilityUsedThisTurn(ability),
        )
    }

    /// Records that the permanent used the ability this turn.
    pub fn mark_ability_used(
        &mut self,
        slot: L::Slot,
        ability: AbilityKey,
    ) -> Result<(), crate::fixed::Full> {
        self.remember(slot, Memo::AbilityUsedThisTurn(ability))
    }

    /// Whether this ability of the permanent, one that can be activated only once, as an
    /// exhaust or power-up ability, has been activated since the object came to be
    /// ([`Memo::AbilityUsedOnce`]).
    pub fn ability_used_once(&self, slot: L::Slot, ability: AbilityKey) -> bool {
        self.memos
            .has(Kinds::USED_THIS_TURN, slot, Memo::AbilityUsedOnce(ability))
    }

    /// Records that the permanent began to activate the ability that can be activated only
    /// once. The memo ends with the object, not with the turn.
    pub fn mark_ability_used_once(
        &mut self,
        slot: L::Slot,
        ability: AbilityKey,
    ) -> Result<(), crate::fixed::Full> {
        self.remember(slot, Memo::AbilityUsedOnce(ability))
    }

    /// Records the use of an ability with an activation limit as its activation begins, so
    /// that a second activation is not offered while the first is on the stack: for the turn,
    /// or for the object's life for an exhaust or power-up ability (see [CR 702.177b]): "Such
    /// an effect allows that action only if you haven't begun to activate an exhaust ability
    /// this turn."
    ///
    /// [CR 702.177b]: https://yawgatog.com/resources/magic-rules/#R702177b
    #[cold]
    #[inline(never)]
    pub fn mark_limited_use(
        &mut self,
        slot: L::Slot,
        limit: vellum_card::Limit,
        ability: AbilityKey,
    ) -> Result<(), crate::fixed::Full> {
        if limit.is_once() {
            self.mark_ability_used_once(slot, ability)
        } else {
            self.mark_ability_used(slot, ability)
        }
    }

    /// Clears every once-each-turn restriction as the next turn begins.
    pub(crate) fn forget_used_this_turn(&mut self) {
        if self.memos.kinds.0 & Kinds::USED_THIS_TURN != 0 {
            let done = self.memos.end(|e| {
                !matches!(
                    e.memo,
                    Memo::CastFromGraveyard | Memo::AbilityUsedThisTurn(_)
                )
            });
            self.settle_ended(done);
        }
    }
}
