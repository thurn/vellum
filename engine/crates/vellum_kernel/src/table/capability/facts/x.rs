//! What an ability with an announced X needs tracked.
//!
//! Implements: none. Reads targets and costs; the parent module owns the rules.

use vellum_card::{Ability, AbilityKind};

use super::super::{Capabilities, Capability};

/// Whether the X announced for a spell or an activated ability decides if its targets, or those of a
/// mode of a spell, can be chosen.
fn x_fills_targets(ability: &Ability) -> bool {
    let mut targets = ability.targets().iter();
    match ability.kind() {
        AbilityKind::Spell => {
            targets.any(vellum_card::TargetSpec::filled_by_x)
                || ability.modes().is_some_and(vellum_card::Modal::filled_by_x)
        }
        AbilityKind::Activated => targets.any(vellum_card::TargetSpec::filled_by_x),
        AbilityKind::Static
        | AbilityKind::Mana
        | AbilityKind::Triggered
        | AbilityKind::Replacement
        | AbilityKind::ManaChange => false,
    }
}

/// An announced X can constrain the targets, the mana spent on X, or both. An ability that limits
/// what mana pays its whole cost is found with those that limit what pays for X.
pub(super) fn x_facts(ability: &Ability) -> Capabilities {
    let targets = x_fills_targets(ability) || ability.takes_x_from_cost();
    let restricted =
        ability.cost().spend_only_on_x().is_some() || ability.spends_only_mana_of_chosen_color();
    Capabilities::when(targets, Capability::XTargets)
        | Capabilities::when(restricted, Capability::SpendOnlyOnX)
}
