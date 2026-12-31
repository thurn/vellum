//! The costs to attack or block that are not mana ([`vellum_card::Governed::AttackCostPart`],
//! [`vellum_card::Governed::AttackOrBlockCostPart`]) which one creature owes (see [CR 508.1h]).
//!
//! "This creature can't attack unless you sacrifice two Islands." is a cost of the creature with the
//! ability. "Green creatures can't attack unless their controller sacrifices a land of their choice
//! for each green creature they control that's attacking." is a cost of every player's creatures that
//! the filter accepts, and each permanent that says it makes another one, which the creature's own
//! controller pays. The permanents that say it are found as attackers are declared.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Reads the costs for the declarations of attackers and blockers.

use vellum_card::{CostPart, Governed, Objects};

use super::combat_rules_on;
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// A cost that a creature owes.
#[derive(Clone, Copy)]
pub(crate) struct AttackToll<S> {
    pub(crate) cost: &'static CostPart,
    /// The permanent whose ability says it: the creature itself, or another permanent.
    pub(crate) source: S,
    /// How many times it is owed: once for each token of a stack whose tokens all say it.
    pub(crate) times: u64,
}

/// The costs that the creature in `slot` owes for attacking or, with `blocking`, for blocking.
#[cold]
#[inline(never)]
pub(crate) fn owed_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    blocking: bool,
) -> Vec<AttackToll<L::Slot>> {
    let of_kind = t.rules_of(RuleKind::AttackCostPart);
    let mut tolls = Vec::new();
    for id in combat_rules_on(s, t, slot).common(of_kind).iter() {
        let cost = if let Governed::AttackOrBlockCostPart(cost) = t.rule(id).what {
            cost
        } else if let Governed::AttackCostPart { cost, .. } = t.rule(id).what {
            if blocking {
                continue;
            }
            cost
        } else {
            unreachable!("a rule of kind `AttackCostPart`");
        };
        tolls.push(AttackToll {
            cost,
            source: slot,
            times: 1,
        });
    }
    let of_a_group = |id| t.rule(id).what.about() != Some(Objects::This);
    if blocking || !of_kind.iter().any(of_a_group) {
        return tolls;
    }
    for (maker, id, you) in makers(s, t, RuleKind::AttackCostPart) {
        if let Governed::AttackCostPart {
            creatures: Objects::All { filter, .. },
            cost,
        } = t.rule(id).what
            && filter.matches(s, t, slot, you, &s.words_of(maker))
        {
            tolls.push(AttackToll {
                cost,
                source: maker,
                times: s.multiplicity(maker),
            });
        }
    }
    tolls
}
