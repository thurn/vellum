//! "Each opponent must attack with at least one creature each combat if able."
//! ([`vellum_card::Governed::AtLeastOneAttacker`]): a requirement of the declaration of attackers as
//! a whole (see [CR 508.1d]): "If the number of requirements that are being obeyed is fewer than the
//! maximum possible number of requirements that could be obeyed without disobeying any restrictions,
//! the declaration of attackers is illegal."
//!
//! Every declaration of some attacker obeys it and the empty one doesn't, so it counts the same
//! for each creature that could be declared first, and changes only whether declaring no
//! attacker is legal. Several permanents that say it ask no more than one does.
//!
//! A creature that could attack only at a cost does not make the empty declaration illegal
//! (see [CR 508.1d]): "If a creature can't attack unless a player pays a cost, that player is not
//! required to pay that cost, even if attacking with that creature would increase the number of
//! requirements being obeyed."
//!
//! In a game with no card that says it, [`demanded`] is one test.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use vellum_card::Governed;

use super::board::AttackBoard;
use super::hosts::Hosts;
use super::solitary::Solitary;
use crate::combat::attack_cost::{self, AttackCosts};
use crate::combat::{attack_parts, attackable, crowded, eligible_attackers};
use crate::continuous::combat_rules::attacks_for_free;
use crate::continuous::rule_change::makers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether the active player, who has declared `count` attackers, still has to declare one. Where teams
/// share their turns each of them is asked for one, and they are counted as [hosts](super::hosts) are.
#[inline]
pub(super) fn demanded<L: Layout>(s: &State<L>, t: &GameTable, count: usize) -> bool {
    count == 0
        && !s.shares_turns()
        && !(t.rules_of(RuleKind::MustAttackYouOrPlaneswalkers)).is_empty()
        && demanded_of(s, t, s.turn().active())
}

/// Whether some permanent has `player` attack with a creature, in a game with a card that says it, or
/// that names whom to attack.
#[cold]
#[inline(never)]
pub(super) fn demanded_of<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    makers(s, t, RuleKind::MustAttackYouOrPlaneswalkers).any(|(_, id, you)| {
        let rule = t.rule(id);
        matches!(rule.what, Governed::AtLeastOneAttacker) && s.is_for(&rule.players, player, you)
    })
}

/// Whether the creature in `slot` could attack something without anyone paying, with no attacker
/// declared yet.
#[cold]
#[inline(never)]
fn attacks_unpaid<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<bool, Full> {
    if attack_parts::owes(s, t, slot) {
        return Ok(false);
    }
    for &opt in attackable::targets(s, t, slot)?.as_slice() {
        let target = attack_cost::target_of(s, opt);
        if crowded::room_at(s, t, target) != Some(0) && attacks_for_free(s, t, slot, target)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether some creature could attack without anyone paying, in a game where none is restricted by
/// what attacks beside it.
#[cold]
#[inline(never)]
pub(super) fn possible<L: Layout>(s: &State<L>, t: &GameTable) -> Result<bool, Full> {
    for slot in eligible_attackers::<L, false>(s, t) {
        if attacks_unpaid(s, t, slot)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether some creature that could attack without anyone paying is in a legal declaration of
/// `board`, or of `solitary`, whose other creatures attack for free.
#[cold]
#[inline(never)]
pub(super) fn completes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    board: &AttackBoard<L::Slot>,
    hosts: &Hosts,
    solitary: &Solitary<L::Slot>,
    costs: Option<&AttackCosts<L>>,
) -> Result<bool, Full> {
    for &pick in &board.eligible {
        if attacks_unpaid(s, t, pick.slot)? && hosts.best(board, s, t, Some(pick), costs)?.is_some()
        {
            return Ok(true);
        }
    }
    for &pick in solitary.eligible() {
        if attacks_unpaid(s, t, pick.slot)? && solitary.best(s, t, Some(pick), costs)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}
