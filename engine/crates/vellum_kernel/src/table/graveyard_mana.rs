//! Which mana abilities of a card in a graveyard the mana solver plans.
//!
//! Implements: none. Classifies mana abilities for the mana solver.

use vellum_card::{Ability, AbilityKind, CostAction, CostPart, Limit, Timing, ZoneSet};

/// Whether an ability is a mana ability of a card in its owner's graveyard whose cost is a fixed
/// mana price and exiling that card, as "{1}, Exile this card from your graveyard: Add one mana of
/// any color." says. It makes one fixed [`vellum_card::ManaSet`] that may be spent on anything.
/// The mana solver plans such a card in the payer's graveyard as a priced source it uses up
/// (`vellum_rules`' `mana::graveyard`).
#[inline]
pub fn is_graveyard_mana(a: &Ability) -> bool {
    // Tested apart, where it is inlined: nearly every mana ability works on the battlefield.
    a.kind() == AbilityKind::Mana && a.zones() == ZoneSet::GRAVEYARD && exiles_for_mana(a)
}

fn exiles_for_mana(a: &Ability) -> bool {
    !a.cost().mana.is_zero()
        && a.cost().mana.x == 0
        && matches!(a.cost().parts(), [CostPart::This(CostAction::Exile)])
        && a.spend().is_none()
        && a.condition().is_none()
        && a.only_if_you_control().is_none()
        && a.timing() != Timing::AsInstant
        && a.limit() == Limit::None
        && a.after_mana().is_empty()
        && a.produces().colors != 0
}
