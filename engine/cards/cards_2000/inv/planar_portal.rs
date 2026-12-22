// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Portal {6}
//! Artifact
//!
//! {6}, {T}: Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Phase draft d01c722670ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarPortal
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::Any,
            Found::ToHand,
        )),
    ])
    .card();
