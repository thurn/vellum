//! "This creature can only attack alone." ([`vellum_card::Governed::OnlyAttacksAlone`]): a
//! restriction broken when another creature is declared beside it (see [CR 508.1c]): "If any
//! restrictions are being disobeyed, the declaration of attackers is illegal."
//!
//! A legal declaration is then one such creature by itself, or any creatures but these. The search
//! for the declaration that obeys the most requirements ([`AttackBoard::best`]) tries the two kinds
//! apart: [`Solitary`] is the first, a board on which no more than one creature may attack, and
//! the main board leaves these creatures out. Once a creature is declared, [`may_join`] says which
//! others still can be.
//!
//! "This creature can't attack alone." and "This creature can't attack unless at least two other
//! creatures attack." are restrictions of the other kind: [`company_to_attack`] is how many creatures
//! the whole declaration needs.
//!
//! In a game with no card that says it or that a creature can't attack alone, each function here
//! is one test.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//!
//! Implements: none. Splits the search for a declaration of attackers (CR 508.1).

use super::hosts::{Host, Hosts};
use super::{AttackBoard, AttackPick};
use crate::bitboard::Bitboard;
use crate::combat::attack_cost::AttackCosts;
use crate::continuous::combat_rules::combat_rules_on;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::Governed;

/// Whether the creature in `slot` can only attack alone (see CR 508.1c).
#[inline]
pub fn only_attacks_alone<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::Alone).is_empty() && is_solitary(s, t, slot)
}

/// [`only_attacks_alone`] in a game with a card that says something of attacking alone.
#[cold]
#[inline(never)]
fn is_solitary<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    combat_rules_on(s, t, slot)
        .common(t.rules_of(RuleKind::Alone))
        .iter()
        .any(|id| matches!(t.rule(id).what, Governed::OnlyAttacksAlone(_)))
}

/// Whether the creature in `slot` can be declared as an attacker beside those of `declared`: always
/// while there are none, and otherwise only if none of them all can only attack alone.
#[inline]
pub(in crate::combat) fn may_join<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
    slot: L::Slot,
) -> bool {
    t.rules_of(RuleKind::Alone).is_empty()
        || declared.is_empty()
        || !(is_solitary(s, t, slot) || declared.any(|other| is_solitary(s, t, other)))
}

/// The fewest creatures that a declaration of attackers with the creature in `slot` has, itself
/// among them (see CR 508.1c): 0 if nothing says so, 2 if it can't attack alone
/// ([`Governed::Alone`]) or without a creature of some kind ([`Governed::UnlessAlso`]), and 3 if it can't attack unless two others do ([`Governed::UnlessOthers`]).
#[inline]
pub(in crate::combat) fn company_to_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> u16 {
    if t.rules_of(RuleKind::Alone).is_empty() {
        0
    } else {
        company(s, t, slot, true)
    }
}

/// [`company_to_attack`] of the declaration of blockers (see CR 509.1b).
#[inline]
pub(super) fn company_to_block<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u16 {
    if t.rules_of(RuleKind::Alone).is_empty() {
        0
    } else {
        company(s, t, slot, false)
    }
}

/// [`company_to_attack`], or with `attacks` false [`company_to_block`], in a game with a card that
/// says something of attacking or blocking alone.
#[cold]
#[inline(never)]
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other rule change asks for company"
)]
fn company<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, attacks: bool) -> u16 {
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::Alone));
    (rules.iter())
        .map(|id| {
            let (attack, block, others) = match t.rule(id).what {
                Governed::Alone { attack, block, .. }
                | Governed::UnlessAlso { attack, block, .. } => (attack, block, 1),
                Governed::UnlessOthers {
                    attack,
                    block,
                    others,
                    ..
                } => (attack, block, others),
                _ => return 0,
            };
            let says = if attacks { attack } else { block };
            if says { u16::from(others) + 1 } else { 0 }
        })
        .max()
        .unwrap_or(0)
}

/// The declarations of one creature that can only attack alone.
pub(super) struct Solitary<S: SlotId>(Option<(AttackBoard<S>, Hosts)>);

impl<S: SlotId> Solitary<S> {
    /// Takes the creatures that can only attack alone out of those `board` can still declare, for a
    /// board of their own. There are none once an attacker is declared, as [`may_join`] left them
    /// out.
    pub(super) fn split_from<L: Layout<Slot = S>>(
        board: &mut AttackBoard<S>,
        s: &State<L>,
        t: &GameTable,
        unmet: &[Host],
        costs: Option<&AttackCosts<L>>,
    ) -> Result<Solitary<S>, Full> {
        let has = |slot| only_attacks_alone(s, t, slot);
        // One that owes a cost wherever it may attack is not among `eligible`, and needs the board.
        if t.rules_of(RuleKind::Alone).is_empty()
            || board.chosen.count > 0
            || !s.battlefield().iter().any(|&slot| has(slot))
        {
            return Ok(Solitary(None));
        }
        let (alone, together) = (board.eligible.iter()).partition(|pick| has(pick.slot));
        board.eligible = together;
        let mut own = AttackBoard {
            limit: board.limit.min(1),
            eligible: alone,
            ..board.clone()
        };
        let hosts = Hosts::of(s, t, unmet.to_vec(), &mut own.eligible, costs)?;
        Ok(Solitary(Some((own, hosts))))
    }

    /// The creatures that can attack so, but those that owe a cost wherever they may attack.
    pub(super) fn eligible(&self) -> &[AttackPick<S>] {
        self.0.as_ref().map_or(&[], |(board, _)| &board.eligible)
    }

    /// The same without the requirements that `of` counts of each creature ([`AttackBoard::less`]).
    pub(super) fn less(&self, of: &dyn Fn(S) -> u32) -> Solitary<S> {
        let less =
            |(board, hosts): &(AttackBoard<S>, Hosts)| (board.less(of), hosts.less(board, of));
        Solitary(self.0.as_ref().map(less))
    }

    /// The same with the requirements that `of` counts too of each creature that is sent to a host
    /// ([`Hosts::with_more`]). Those of the board count them already.
    pub(super) fn sent_with_more(self, of: &dyn Fn(S) -> u32) -> Solitary<S> {
        Solitary(self.0.map(|(board, hosts)| {
            let hosts = hosts.with_more(&board, of);
            (board, hosts)
        }))
    }

    /// The most requirements that such a declaration obeys, or the one with `pick` attacking.
    /// `None` if there is none.
    pub(super) fn best<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        pick: Option<AttackPick<S>>,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<Option<u32>, Full> {
        match &self.0 {
            Some((board, hosts)) => hosts.best(board, s, t, pick, costs),
            None => Ok(None),
        }
    }
}
