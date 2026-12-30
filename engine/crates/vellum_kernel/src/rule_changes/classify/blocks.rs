//! Bans on blocking about the creatures a filter accepts.
//!
//! Implements: none. The parent module's rules.

use vellum_card::{Filter, Objects, Players, RuleChange};

use super::super::filters::{
    of_a_permanent_beside_a_target, of_a_permanent_or_an_amount,
    of_a_permanent_or_the_chosen_parity,
};
use super::super::{RuleKind, Unchecked};

/// The kind of `rule`, "[creatures] can't block", about the creatures `filter` accepts.
pub(super) fn of_group(rule: &RuleChange, filter: Filter) -> Result<RuleKind, Unchecked> {
    if !of_a_permanent_or_an_amount(filter)
        && !of_a_permanent_beside_a_target(filter)
        && !of_a_permanent_or_the_chosen_parity(filter)
    {
        return Err(Unchecked::Filter);
    }
    // "Creatures controlled by that player": read for the target or for its controller, or for
    // the player a trigger is about, as a reflexive ability of an attack trigger says it of the
    // defending player.
    if matches!(
        rule.players,
        Players::You
            | Players::Target(_)
            | Players::ControllerOf(Objects::Target(_))
            | Players::ThatPlayer
    ) {
        Ok(RuleKind::CantBlock)
    } else {
        Err(Unchecked::Players)
    }
}
