// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrecking Beast {5}{G}{G}
//! Creature — Beast, 6/6
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Trample
// End of the generated card header.
// Provisional (unread c6a688e93a29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreckingBeast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::riot()])
    .card();
