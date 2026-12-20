// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Propagator {3}
//! Artifact Creature — Myr, 1/1
//!
//! {3}, {T}: Create a token that's a copy of this creature.
// End of the generated card header.
// Phase draft 11af1ae3150b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrPropagator
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .effect(&create_copy(you(), this()))],
    )
    .card();
