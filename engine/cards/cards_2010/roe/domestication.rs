// Generated from the card store by `just card header`: notes go below the end marker.
//! Domestication {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! At the beginning of your end step, if enchanted creature's power is 4 or greater, sacrifice this
//! Aura.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Whether the enchanted creature is big enough to be let go.
const GROWN: Condition = Condition::Is(Objects::AttachedTo, power_at_least(4));

pub static CARD: CardDef = Printed::Domestication
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&GROWN)
            .effect(&sacrifice(this())),
    ])
    .card();
