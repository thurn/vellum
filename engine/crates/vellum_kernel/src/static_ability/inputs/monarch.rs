//! Which static abilities ask who the monarch is.
//!
//! Implements: none. The capability of the card table that this selects says when it is read.

use vellum_card::{Ability, Condition, Modification, PlayerDesignation};

use super::player_rules::player_rule_condition;
use super::state_condition;

/// Whether the layers, or a state trigger matched against their stored results, read who the
/// monarch is for `ability`: "as long as you're the monarch". No bit of [`super::Inputs`] is left
/// for it, so the card table keeps the answer for the whole game.
pub(crate) fn reads_monarch(ability: &Ability) -> bool {
    // "The monarch controls enchanted creature" reads it with no condition (see CR 613.1b).
    if (ability.layer()).is_some_and(|spec| {
        spec.modifications
            .contains(&Modification::ControlledByMonarch)
    }) {
        return true;
    }
    let of_layer = ability.layer().and_then(|spec| spec.condition.as_ref());
    [
        of_layer,
        player_rule_condition(ability),
        state_condition(ability),
    ]
    .into_iter()
    .flatten()
    .any(|condition| {
        condition.any(&|part| matches!(part, Condition::Holds(_, PlayerDesignation::Monarch)))
    })
}
