// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhalfirin Void
//! Land
//!
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread 9721e247a43d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhalfirinVoid
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
