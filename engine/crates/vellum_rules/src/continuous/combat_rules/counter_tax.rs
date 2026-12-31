//! A cost to attack counted apart for each attacker: "Each creature with one or more counters on it
//! can't attack you or planeswalkers you control unless its controller pays {X}, where X is the
//! number of counters on that creature." ([`Governed::AttackTaxPerCounter`]). Every other cost to
//! attack a player is the same for each creature that attacks them.
//!
//! "This turn, creatures can't attack unless their controller pays {X} for each attacking creature
//! they control." ([`Governed::AttackCostAnywhereBy`]) is found here too ([`anywhere`]): each attacker
//! owes it whatever it attacks, so it belongs to the attacker and to no player attacked.
//!
//! Implements: none. The declaration of attackers pays the cost (see CR 508.1h).

use vellum_card::{Governed, ManaCost};

use super::{attack_prices, combat_rules_for, cost_of_makers};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;

/// Whether some card of the game makes attacking cost mana that each attacker owes apart: for each
/// counter on it, or wherever it attacks ([`anywhere`]).
#[inline]
pub(crate) fn tax_per_counter_possible(t: &GameTable) -> bool {
    let kind = t.rules_of(RuleKind::AttackCost);
    !kind.is_empty()
        && (kind.iter()).any(|id| {
            matches!(
                t.rule(id).what,
                Governed::AttackTaxPerCounter | Governed::AttackCostAnywhereBy(_)
            )
        })
}

/// The generic mana that each creature `player` attacks with owes, whatever it attacks: the
/// amounts that the effects in force for that player began with, added up (see [CR 508.1h]). Nothing,
/// after one test, while no such effect is in force.
///
/// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
pub(crate) fn anywhere<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u64 {
    let in_force = s.started_rules_for(player);
    let in_force = in_force.common(t.rules_of(RuleKind::AttackCost));
    if in_force.is_empty() {
        return 0;
    }
    (s.started_rules_each(player, in_force))
        .filter(|&(id, _)| matches!(t.rule(id).what, Governed::AttackCostAnywhereBy(_)))
        .fold(0, |sum, (_, by)| sum + u64::from(by))
}

/// Whether the creature in `slot` may owe mana of its own that [`tax_per_counter`] finds: it has a
/// counter while attacking some defending player costs mana for those, or every creature owes some
/// ([`anywhere`]).
pub(crate) fn owes_apart<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    tax_per_counter_possible(t)
        && (anywhere(s, t, s.controller(slot)) > 0
            || (counters_cost_now(s, t) && s.all_counters_on_each(slot) > 0))
}

/// Whether some attacker may owe mana apart now ([`tax_per_counter`]).
pub(crate) fn tax_per_counter_in_force<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    tax_per_counter_possible(t)
        && ((s.active_players()).any(|player| anywhere(s, t, player) > 0)
            || counters_cost_now(s, t))
}

/// Whether attacking some defending player costs mana for each counter on the attacker now.
fn counters_cost_now<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    tax_per_counter_possible(t)
        && (s.defending_players()).any(|player| {
            (combat_rules_for(s, t, player)
                .common(t.rules_of(RuleKind::AttackCost))
                .iter())
            .any(|id| matches!(t.rule(id).what, Governed::AttackTaxPerCounter))
        })
}

/// How much generic mana the creature in `slot` owes for its counters if it attacks `target`: the
/// number of counters of every kind on it, once for each permanent of the player attacked, or of
/// the controller of the planeswalker attacked, that asks for them (see [CR 508.1h]). Of a stack of
/// tokens, what one of them owes. It is a number and not a cost, since a creature may have more
/// counters than a printed cost can say. Beside them, what it owes wherever it attacks ([`anywhere`]),
/// which is all it owes for a battle. Zero after one test in a game with no card that asks.
///
/// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
#[inline]
pub(crate) fn tax_per_counter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
) -> Result<u64, Full> {
    if tax_per_counter_possible(t) {
        tax_in_a_game_with_one(s, t, slot, target)
    } else {
        Ok(0)
    }
}

/// [`tax_per_counter`] in a game with a card that asks for it.
#[cold]
#[inline(never)]
fn tax_in_a_game_with_one<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
) -> Result<u64, Full> {
    let anywhere = anywhere(s, t, s.controller(slot));
    let defending = match target {
        AttackTarget::Player(player) => player,
        AttackTarget::Planeswalker(walker) => s.controller(walker),
        AttackTarget::Battle(_) | AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
            return Ok(anywhere);
        }
    };
    let counters = u64::try_from(s.counters(slot).total().to_i64()).unwrap_or(0);
    let in_force = combat_rules_for(s, t, defending).common(t.rules_of(RuleKind::AttackCost));
    if counters == 0 || in_force.is_empty() {
        return Ok(anywhere);
    }
    // One mana for each permanent that asks, which stands for the whole of its cost.
    let asking = cost_of_makers(s, t, in_force, |_, controller, what| {
        let asks = controller == defending && matches!(what, Governed::AttackTaxPerCounter);
        Ok(if asks {
            ManaCost::generic(1)
        } else {
            ManaCost::NONE
        })
    })?;
    counters
        .checked_mul(asking.generic.into())
        .and_then(|counted| counted.checked_add(anywhere))
        .ok_or(Full::here())
}

/// Whether the creature in `slot` attacks `target` without paying mana or life for what it attacks.
pub(crate) fn attacks_for_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
) -> Result<bool, Full> {
    Ok(attack_prices::is_free(s, t, target)? && tax_per_counter(s, t, slot, target)? == 0)
}
