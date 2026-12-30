//! A cost to attack counted apart for each attacker: "Each creature with one or more counters on it
//! can't attack you or planeswalkers you control unless its controller pays {X}, where X is the
//! number of counters on that creature." ([`Governed::AttackTaxPerCounter`]). Every other cost to
//! attack a player is the same for each creature that attacks them.
//!
//! Implements: none. The declaration of attackers pays the cost (see CR 508.1h).

use vellum_card::{Governed, ManaCost};

use super::{attack_prices, combat_rules_for, cost_of_makers};
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;

/// Whether some card of the game makes attacking cost mana for each counter on the attacker.
#[inline]
pub(crate) fn tax_per_counter_possible(t: &GameTable) -> bool {
    let kind = t.rules_of(RuleKind::AttackCost);
    !kind.is_empty()
        && (kind.iter()).any(|id| matches!(t.rule(id).what, Governed::AttackTaxPerCounter))
}

/// Whether attacking some defending player costs mana for each counter on the attacker now.
pub(crate) fn tax_per_counter_in_force<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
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
/// counters than a printed cost can say. Zero for a battle, and after one test in a game with no
/// card that asks.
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
    let defending = match target {
        AttackTarget::Player(player) => player,
        AttackTarget::Planeswalker(walker) => s.controller(walker),
        AttackTarget::Battle(_) | AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
            return Ok(0);
        }
    };
    let counters = u64::try_from(s.counters(slot).total().to_i64()).unwrap_or(0);
    let in_force = combat_rules_for(s, t, defending).common(t.rules_of(RuleKind::AttackCost));
    if counters == 0 || in_force.is_empty() {
        return Ok(0);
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
