// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Propagator {3}
//! Artifact Creature — Myr, 1/1
//!
//! {3}, {T}: Create a token that's a copy of this creature.
// End of the generated card header.
// Provisional (unread 11af1ae3150b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrPropagator
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .effect(&create_copy(you(), this()))],
    )
    .card();
