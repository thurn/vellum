//! What one creature may attack, when a restriction keeps it from attacking some players
//! ([`vellum_card::Governed::AttackYouOrYourPlaneswalkers`]), as "Each creature that's
//! enchanted by an Aura you control can't attack you or planeswalkers you control." says (see
//! [CR 508.1c]): "The active player checks each creature they control to see whether it's
//! affected by any restrictions (effects that say a creature can't attack, or that it can't
//! attack unless some condition is met)." A barred player and the planeswalkers they control
//! leave the creature's list of targets. A battle stays on it, whoever protects it, since the
//! restriction names no battle.
//!
//! Only the declaration of attackers asks. A creature put onto the battlefield attacking may
//! attack a player it is barred from (see [CR 508.4c]).
//!
//! With costs to attack in force too, a creature barred from every target that is free has to
//! pay wherever it attacks ([`always_pays`]). It is then offered only while some target of its
//! own can be paid for, and no requirement makes it attack (see [CR 508.1d]): "If a creature
//! can't attack unless a player pays a cost, that player is not required to pay that cost". It
//! is not counted as the company of a creature that can't attack alone, so such an attack may
//! be refused though it could be paid, but is never left without a legal answer.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c
//!
//! Implements: none. The combat module declares the rules of declaring attackers (CR 508.1).

use vellum_card::Types;

use super::unattackable::declared_targets;
use super::{attack_cost, battles};
use crate::PlayerSet;
use crate::continuous::combat_rules;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;

/// The players the creature in `slot` can't attack, nor their planeswalkers. Nobody, after one
/// test, in a game with no card that says it.
#[inline]
pub(crate) fn barred<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> PlayerSet {
    let of_kind = t.rules_of(RuleKind::CantAttackYou);
    if of_kind.is_empty() {
        PlayerSet::default()
    } else {
        combat_rules::players_barring(s, t, slot, of_kind)
    }
}

/// Whether some battle is left to attack for a creature that can attack no player, of those
/// whose protector `may_face` accepts.
#[cold]
#[inline(never)]
pub(crate) fn battle_left<L: Layout>(s: &State<L>, may_face: impl Fn(Seat) -> bool) -> bool {
    s.permanents_with_derived().any(|(slot, d)| {
        d.types.contains(Types::BATTLE)
            && battles::attackable(s, slot)
            && s.protector(slot).is_some_and(&may_face)
    })
}

/// The player that attacking the permanent in `slot` counts as attacking for these
/// restrictions: a planeswalker's controller, and nobody for a battle, even one that is a
/// planeswalker too, since a creature then attacks it as a battle.
fn faced<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<Seat> {
    match battles::attacked(s, slot) {
        AttackTarget::Planeswalker(walker) => Some(s.controller(walker)),
        AttackTarget::Player(_) | AttackTarget::Battle(_) | AttackTarget::Removed => None,
    }
}

/// Removes from `targets`, what a creature could attack, each player `attacker` is barred from
/// and that player's planeswalkers.
#[inline]
pub(super) fn keep_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let barred = barred(s, t, attacker);
    if barred.is_empty() {
        Ok(())
    } else {
        remove(s, barred, targets)
    }
}

/// [`keep_targets`] for a creature some player bars.
#[cold]
#[inline(never)]
fn remove<L: Layout>(
    s: &State<L>,
    barred: PlayerSet,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &opt in targets.as_slice() {
        let player = if let Opt::AttackPlayer(player) = opt {
            Some(player)
        } else if let Opt::Defender(Some(slot)) = opt {
            faced(s, slot)
        } else {
            // `Opt::Defender(None)`, the one defending player.
            s.defending_players().sole()
        };
        if player.is_none_or(|player| !barred.contains(player)) {
            kept.push(opt)?;
        }
    }
    *targets = kept;
    Ok(())
}

/// Whether the creature in `slot` may join the band of `first`, a declared attacker, and so
/// attack what it attacks (see CR 702.22d: "All creatures in an attacking band must attack the
/// same player, planeswalker, or battle.").
pub(super) fn may_join<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    first: L::Slot,
) -> bool {
    let barred = barred(s, t, slot);
    if barred.is_empty() {
        return true;
    }
    let player = match s.object(first).attack_target() {
        Some(AttackTarget::Player(player)) => Some(player),
        Some(AttackTarget::Planeswalker(walker)) => Some(s.controller(walker)),
        Some(AttackTarget::Battle(_) | AttackTarget::Removed) | None => None,
    };
    player.is_none_or(|player| !barred.contains(player))
}

/// What a creature that the players of `barred` bar may attack.
fn targets_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    barred: PlayerSet,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut targets = declared_targets(s, t)?;
    remove(s, barred, &mut targets)?;
    Ok(targets)
}

/// Whether the creature in `slot` is barred from some player and owes a cost to attack each
/// target it has left. With one defending player it never does: only a battle, which costs
/// nothing to attack, is left to a creature barred from that player.
pub(super) fn always_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<bool, Full> {
    let barred = barred(s, t, slot);
    if barred.is_empty()
        || t.rules_of(RuleKind::AttackCost).is_empty()
        || s.defending_players().count() < 2
    {
        return Ok(false);
    }
    for &opt in targets_of::<L>(s, t, barred)?.as_slice() {
        let Opt::AttackPlayer(player) = opt else {
            return Ok(false);
        };
        if combat_rules::attack_cost(s, t, player)?.is_zero() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether the active player can pay for the creature in `slot`, one that [`always_pays`], to
/// attack some player it may, with the creatures attacking already.
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<bool, Full> {
    let mut targets = targets_of::<L>(s, t, barred(s, t, slot))?;
    attack_cost::keep_players_payable_for(s, t, slot, &mut targets)?;
    Ok(!targets.as_slice().is_empty())
}
