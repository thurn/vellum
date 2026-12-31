// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Sphere {0}
//! Artifact
//!
//! {T}, Sacrifice this artifact: The next time a source of your choice would deal damage to you
//! this turn, prevent half that damage, rounded down.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkSphere
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &prevent_half_next_damage_from_chosen_source(Players::You, &Filter::Any),
        ),
    ])
    .card();
