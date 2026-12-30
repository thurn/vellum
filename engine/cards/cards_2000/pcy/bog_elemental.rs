// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Elemental {3}{B}{B}
//! Creature — Elemental, 5/4
//!
//! Protection from white
//! At the beginning of your upkeep, sacrifice this creature unless you sacrifice a land.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogElemental
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::LAND))]),
        )),
    ])
    .card();
