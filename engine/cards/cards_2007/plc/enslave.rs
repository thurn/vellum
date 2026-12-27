// Generated from the card store by `just card header`: notes go below the end marker.
//! Enslave {4}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! At the beginning of your upkeep, enchanted creature deals 1 damage to its owner.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Enslave
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&damage_from(
            Objects::AttachedTo,
            &Recipients::Players(owner_of(Objects::AttachedTo)),
            Amount::Fixed(1),
        )),
    ])
    .card();
