// Generated from the card store by `just card header`: notes go below the end marker.
//! Grotag Bug-Catcher {1}{R}
//! Creature — Goblin Warrior, 1/2
//!
//! Trample
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each creature in your party.
//! (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread c531d0914f4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrotagBugCatcher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Party(Players::You),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
