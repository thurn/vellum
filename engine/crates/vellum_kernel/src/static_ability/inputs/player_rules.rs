//! What the layers read to find the players a static ability changes a rule for: the ability's
//! condition, and whom its creature attacks for a rule about "defending player".
//!
//! Implements: none. Reads card definitions for the parent module (see CR 508.5).

use vellum_card::{Ability, AbilityKind, Players};

use super::Inputs;

/// Which creatures are attacking, and whom, if `ability` changes a rule for the player its creature
/// attacks, as "defending player can't cast spells" does: a new attacker, or a new player
/// attacked, changes whom the rule is for. Nothing for any other ability.
pub(super) fn of_defending_player(ability: &Ability) -> Inputs {
    let is_for_defender = ability.kind() == AbilityKind::Static
        && (ability.rule()).is_some_and(|rule| rule.players == Players::DefendingPlayer);
    if is_for_defender {
        Inputs::ATTACKERS
    } else {
        Inputs::NONE
    }
}

/// Conditions for rules checked after the layers (see CR 613.11). The conditions of a
/// permanent's own rules are read when applying those rules, without caching their result.
pub(super) fn player_rule_condition(ability: &Ability) -> Option<&'static vellum_card::Condition> {
    let condition = ability.condition()?;
    let (AbilityKind::Static, Some(rule)) = (ability.kind(), ability.rule()) else {
        return None;
    };
    // A permission's "as long as [this] attacked this turn" is read as plays are offered, by no layer.
    crate::rule_changes::RuleKind::of(rule)
        .is_ok_and(|kind| {
            kind.of_players()
                && !(kind.permits_playing() && crate::static_ability::reads_as_asked(condition))
        })
        .then_some(condition)
}
