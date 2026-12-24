// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullmead Cauldron {4}
//! Artifact
//!
//! {T}: You gain 1 life.
//! {T}, Discard a card: You gain 3 life.
// End of the generated card header.
// Provisional (unread d443de2adaad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullmeadCauldron
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
        ]))
        .effect(&gain_life(you(), 3)),
    ])
    .card();
