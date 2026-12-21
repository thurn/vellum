// Generated from the card store by `just card header`: notes go below the end marker.
//! Blasted Landscape
//! Land
//!
//! {T}: Add {C}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft ab85046c016d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlastedLandscape
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
