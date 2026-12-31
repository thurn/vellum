//! Which of the creatures declared as attackers had to attack, for "if that creature had to attack
//! this combat" ([`vellum_card::Condition::HadToAttackThisCombat`]).
//!
//! A creature had to attack if some requirement to attack applied to it as it was declared
//! ([CR 508.1d]): "The active player checks each creature they control to see whether it's affected by
//! any requirements (effects that say a creature attacks if able, or that it attacks if some condition
//! is met)." That is not the number the declaration must obey
//! ([`super::must_attack_count_at`]): a requirement applies also to a creature that owed a cost to
//! attack, and one to attack a certain player also to a creature that couldn't attack that player.
//! "Each opponent must attack you with at least one creature" is a requirement of the player and of no
//! creature ([`super::hosts`]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Reads the requirements of the declaration of attackers (CR 508.1).

use super::toll;
use crate::bitboard::Bitboard;
use crate::combat::{attacks_others, attacks_permanent, attacks_player};
use crate::continuous::combat_rules::{combat_requirement_count, combat_rules_on};
use crate::continuous::rule_change::groups;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Notes each of `attackers`, the creatures just declared, that had to attack
/// ([`State::note_had_to_attack`]). Only in a game with a card that asks.
#[cold]
#[inline(never)]
pub(in crate::combat) fn note_attackers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // "If a creature attacks, all of them attack if able" asks nothing of the only attacker.
    let together = s.each_token(attackers).count() > 1;
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if attackers.contains(slot) && is_required(s, t, slot, together) {
            s.note_had_to_attack(slot)?;
        }
    }
    Ok(())
}

/// Whether some requirement to attack applies to the creature in `slot` itself. `together` says that
/// another creature attacks too.
fn is_required<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, together: bool) -> bool {
    if !s.goaders_of(t, slot).is_empty() {
        return true;
    }
    let on = combat_rules_on(s, t, slot);
    let must_attack = on.common(t.rules_of(RuleKind::MustAttack));
    combat_requirement_count(s, t, slot, must_attack) > 0
        || !attacks_player::aimed_rules(t, must_attack).is_empty()
        || groups::count(s, t, slot, RuleKind::MustAttack) > 0
        || together && toll::conditional(s, t, slot) > 0
        || attacks_others::count(s, t, slot) > 0
        || attacks_player::of_hosts(s, t, slot, None) > 0
        || attacks_something(s, t, slot)
}

/// Whether an effect requires the creature in `slot` to attack a permanent that is still on the
/// battlefield, or as one of its controller's creatures to attack a player.
fn attacks_something<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::AttacksPermanent).is_empty()
        && ((s.battlefield().iter())
            .any(|&other| attacks_permanent::obeyed_by(s, t, slot, other) > 0)
            || (s.defending_players().in_seat_order())
                .any(|player| attacks_player::of_effects_on_controller(s, t, slot, player) > 0))
}
