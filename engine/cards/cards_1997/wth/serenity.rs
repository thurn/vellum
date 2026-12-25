// Generated from the card store by `just card header`: notes go below the end marker.
//! Serenity {1}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, destroy all artifacts and enchantments. They can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread 19ea4bdf1db0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Serenity
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &destroy_without_regeneration(permanents(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]))),
        ),
    ])
    .card();
