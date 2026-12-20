// Generated from the card store by `just card header`: notes go below the end marker.
//! Parcel Myr {1}{U}
//! Artifact Creature — Clue Myr, 2/1
//!
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft 3d405b4cb0eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParcelMyr
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
