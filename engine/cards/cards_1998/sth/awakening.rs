// Generated from the card store by `just card header`: notes go below the end marker.
//! Awakening {2}{G}{G}
//! Enchantment
//!
//! At the beginning of each upkeep, untap all creatures and lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Awakening
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &Effect::Untap(permanents(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]))),
        ),
    ])
    .card();
