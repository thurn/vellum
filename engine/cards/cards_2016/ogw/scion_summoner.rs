// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion Summoner {2}{G}
//! Creature — Eldrazi Drone, 2/2
//!
//! Devoid (This card has no color.)
//! When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has
//! "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 85963209165e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::ScionSummoner
    .keywords(Keywords::DEVOID)
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_SCION, 1))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
