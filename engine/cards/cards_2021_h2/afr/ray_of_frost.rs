// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Frost {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, if enchanted creature is red, tap it.
//! As long as enchanted creature is red, it loses all abilities.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Enchanted creature is red."
const RED: Condition = Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::RED));

pub static CARD: CardDef = Printed::RayOfFrost
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)).only_if(&RED),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(RED),
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
