// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhalfirin Void
//! Land
//!
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 9721e247a43d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhalfirinVoid
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
