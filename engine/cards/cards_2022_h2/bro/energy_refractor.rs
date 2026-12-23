// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Refractor {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {2}: Add one mana of any color.
// End of the generated card header.
// Phase draft f5d1fe4eda1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnergyRefractor
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::mana(Cost::mana(mana("{2}")), ManaSet::any_color(1)),
    ])
    .card();
