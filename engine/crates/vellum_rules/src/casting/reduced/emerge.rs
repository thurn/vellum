//! The toughness of the creature sacrificed for a spell's emerge cost, which "the sacrificed
//! creature's toughness" reads once the spell has become a permanent.
//!
//! Implements: none. The parent module implements emerge (CR 702.119); this notes a number for it.
//!
//! Per [CR 702.119a], "'Emerge [cost]' means 'You may cast this spell by paying [cost] and
//! sacrificing a creature rather than paying its mana cost'". The creature is read as it is
//! sacrificed, which is as it last existed on the battlefield (see [CR 608.2h]): "the effect uses
//! the object's last known information." The spell remembers the number
//! ([`Memo::EmergeToughness`]) and the permanent it becomes keeps it. A toughness of 0 or less
//! leaves no memo: whether the cost was paid is [`vellum_card::CastingKind::Emerge`], which the
//! spell remembers either way.
//!
//! [CR 702.119a]: https://yawgatog.com/resources/magic-rules/#R702119a
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use crate::card::ReducingKeyword;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::state::{Memo, ObjectRef, State};
use crate::table::{Capability, GameTable};

/// Has `spell` remember the toughness of the permanent in `slot`, which its emerge cost is about
/// to sacrifice, in a game with a card that reads it. Any other reduced cost notes nothing.
#[cold]
#[inline(never)]
pub(super) fn note_toughness<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    keyword: ReducingKeyword,
    spell: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if keyword != ReducingKeyword::Emerge || !t.can(Capability::ReadsEmergeToughness) {
        return Ok(());
    }
    let toughness = s.toughness(t, slot).to_i64().max(0);
    let toughness = L::Count::try_from_i64(toughness).ok_or(Full::here())?;
    if toughness.is_zero() {
        return Ok(());
    }
    s.remember(spell.slot, Memo::EmergeToughness(toughness))
}
