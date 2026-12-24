// Generated from the card store by `just card header`: notes go below the end marker.
//! Seat of the Synod
//! Artifact Land
//!
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (unread 1cc6809f792d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeatOfTheSynod
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])
    .card();
