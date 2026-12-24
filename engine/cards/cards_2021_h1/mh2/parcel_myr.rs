// Generated from the card store by `just card header`: notes go below the end marker.
//! Parcel Myr {1}{U}
//! Artifact Creature — Clue Myr, 2/1
//!
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread 3d405b4cb0eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParcelMyr
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
