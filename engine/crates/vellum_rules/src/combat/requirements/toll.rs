//! "If a creature an opponent controls attacks, all creatures that opponent controls attack if able."
//! ([`vellum_card::Governed::AllAttackIfAnyDoes`]): a requirement on every creature of the attacking
//! player that asks nothing of a declaration with no attacker (see [CR 508.1d]): "The active player
//! checks each creature they control to see whether it's affected by any requirements (effects that
//! say a creature attacks if able, or that it attacks if some condition is met)."
//!
//! "If a creature you control attacks, this creature also attacks if able."
//! ([`vellum_card::Governed::AttacksIfOthersAttack`]) is the same requirement of one creature
//! ([`super::if_others`]), and "If a creature with a magnet counter on it attacks, all creatures
//! with magnet counters on them attack if able." of some of them ([`super::together`]), which
//! counts once one of those is declared. "If this creature attacks, all creatures you control attack
//! if able." ([`vellum_card::Governed::AllAttackIfThisDoes`]) is one of every creature once that one
//! is declared ([`super::if_this`]). [`conditional`] counts all four.
//!
//! So a declaration of some attackers counts one more requirement for each creature in it and each
//! such permanent, and must obey the most that any declaration of attackers can. Declaring no
//! attacker stays legal while the other requirements ask nothing ([`allows_no_attack`]). A creature
//! that owes a cost wherever it may attack is never required to
//! ([`super::must_attack_count_at`]).
//!
//! Where teams share their turns, each of the four is about the creatures of one player and a
//! teammate's attack sets off none of them, so [`super::together`] counts them all.
//!
//! In a game with no card that says it, [`count`] is one test.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use super::hosts::Hosts;
use super::solitary::Solitary;
use super::{AttackBoard, AttackPick, if_others, if_this, together};
use crate::combat::attack_cost::AttackCosts;
use crate::continuous::rule_change::makers;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::Governed;

/// How many permanents say so of the active player's creatures now, each a requirement of its own on
/// each of them.
#[inline]
pub(super) fn count<L: Layout>(s: &State<L>, t: &GameTable) -> u32 {
    if t.rules_of(RuleKind::AllAttackIfAnyDoes).is_empty() || s.shares_turns() {
        0
    } else {
        count_in_force(s, t)
    }
}

/// [`count`] in a game with a card that says it.
#[cold]
#[inline(never)]
fn count_in_force<L: Layout>(s: &State<L>, t: &GameTable) -> u32 {
    let active = s.turn().active();
    makers(s, t, RuleKind::AllAttackIfAnyDoes)
        .filter(|&(_, id, you)| {
            let rule = t.rule(id);
            matches!(rule.what, Governed::AllAttackIfAnyDoes)
                && s.is_for(&rule.players, active, you)
        })
        .fold(0, |count, _| count + 1)
}

/// How many requirements of the creature in `slot` count only once some creature attacks: the
/// [`count`] on each creature, those of the creatures declared ([`if_this::count`]), its own
/// ([`if_others::count`]), and those it has with some other creatures of which one attacks by now
/// ([`together::count`]).
pub(super) fn conditional<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    let sets = together::count(s, t, slot);
    if s.shares_turns() {
        return sets;
    }
    count(s, t) + if_this::count(s, t) + if_others::count(s, t, slot) + sets
}

/// Whether some creature may have a [`conditional`] requirement that any attack sets off.
#[inline]
pub(super) fn conditional_possible<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    !s.shares_turns() && (if_others::possible(t) || count(s, t) > 0 || if_this::count(s, t) > 0)
}

/// Whether declaring no attacker is legal though attacking would obey requirements: some of them
/// count only once some creature attacks ([`conditional`]), and no declaration obeys any other.
/// `board` has no attacker declared.
#[cold]
#[inline(never)]
pub(super) fn allows_no_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    board: &AttackBoard<L::Slot>,
    hosts: &Hosts,
    solitary: &Solitary<L::Slot>,
    costs: Option<&AttackCosts<L>>,
) -> Result<bool, Full> {
    let of = |slot| conditional(s, t, slot);
    let others = (hosts.less(board, &of))
        .best(&board.less(&of), s, t, None, costs)?
        .max(solitary.less(&of).best(s, t, None, costs)?);
    Ok(others.unwrap_or(0) == 0)
}

impl<S: SlotId> AttackBoard<S> {
    /// The same without the requirements that `of` counts of each creature still to declare. One that
    /// counts none has none of these: it owes a cost.
    pub(super) fn less(&self, of: &dyn Fn(S) -> u32) -> AttackBoard<S> {
        let eligible = (self.eligible.iter())
            .map(|&pick| AttackPick {
                required: pick.required.saturating_sub(of(pick.slot)),
                ..pick
            })
            .collect();
        AttackBoard {
            eligible,
            ..self.clone()
        }
    }
}
