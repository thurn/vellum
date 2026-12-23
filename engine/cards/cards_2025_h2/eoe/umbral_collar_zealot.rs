// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbral Collar Zealot {1}{B}
//! Creature — Human Cleric, 3/2
//!
//! Sacrifice another creature or artifact: Surveil 1. (Look at the top card of your library. You
//! may put it into your graveyard.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UmbralCollarZealot
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE.union(Types::ARTIFACT)),
        )]))
        .effect(&surveil(you(), 1)),
    ])
    .card();
