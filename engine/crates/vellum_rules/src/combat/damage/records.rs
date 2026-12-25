//! What a game with a card that asks keeps of damage as it is dealt: which players were dealt
//! damage this turn, and what dealt it to them or to a permanent.
//!
//! Implements: CR 702.54a

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Count, ObjectRef, State};
use crate::table::Capability;

/// Notes that `player` was dealt damage this turn, for bloodthirst ([CR 702.54a]): "If an
/// opponent was dealt damage this turn, this permanent enters with N +1/+1 counters on it."
/// Only damage more than 0 reaches here, after prevention, and damage to a planeswalker is
/// dealt to the planeswalker, not its controller. The caller asks the table first, so a game
/// with no card that reads the flag pays one test.
///
/// Combat damage is noted too, for a card that asks how much the player was dealt, by what kind
/// of creature, or whether its controller dealt some with such a creature. What the source is counts as it deals the damage, so its kinds are read
/// first, while the layer results are still fresh.
///
/// [CR 702.54a]: https://yawgatog.com/resources/magic-rules/#R70254a
#[cold]
#[inline(never)]
pub(super) fn note_dealt_damage<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
    amount: L::Count,
    combat: bool,
) -> Result<(), Full> {
    let (s, t) = (&mut *game.state, game.table);
    if combat && t.can(Capability::CombatDamageDealt) {
        if s.is_current(source) && s.object(source.slot).on_battlefield() {
            s.note_damager_kinds(t, player, source.slot)?;
            if t.can(Capability::ReadsDamagedPlayers) {
                s.remember_combat_damaged(source.slot, player)?;
            }
        }
        s.count_by(t, Count::CombatDamageTaken, player, amount)?;
    }
    s.flag_turn(t, crate::state::TurnFlag::DealtDamage, player);
    Ok(())
}

/// Has the permanent in `slot`, dealt damage by `source`, remember it for the turn, for an
/// ability that triggers as "a creature dealt damage by this creature this turn dies"
/// ([`vellum_card::Filter::DealtDamageByThisThisTurn`]). A source that is no permanent now, or
/// that left and returned as a new object (see CR 400.7), has no such ability to trigger.
#[cold]
#[inline(never)]
pub(super) fn note_damaged_by<L: Layout>(
    s: &mut State<L>,
    source: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if s.is_current(source) && s.object(source.slot).on_battlefield() {
        s.remember_damaged_by(slot, source)?;
    }
    Ok(())
}
