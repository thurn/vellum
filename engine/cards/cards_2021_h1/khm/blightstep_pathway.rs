// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightstep Pathway
//! Land
//!
//! {T}: Add {B}.
//!
//! Searstep Pathway
//! Land
//!
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft c8ebf47f64f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BlightstepPathway,
    PrintedShape::BlightstepPathway,
    &[
        Printed::BlightstepPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))]),
        Printed::SearstepPathway.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))]),
    ],
);
