// Generated from the card store by `just card header`: notes go below the end marker.
//! Oboro, Palace in the Clouds
//! Legendary Land
//!
//! {T}: Add {U}.
//! {1}: Return Oboro to its owner's hand.
// End of the generated card header.
// Phase draft cafc000b9edf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OboroPalaceInTheClouds
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&return_to_hand(this())),
    ])
    .card();
