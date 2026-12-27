// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbiter of Knollridge {6}{W}
//! Creature — Giant Wizard, 5/5
//!
//! Vigilance
//! When this creature enters, each player's life total becomes the highest life total among all
//! players.
// End of the generated card header.
// Provisional (unread fffa1cf2c4cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Players;

pub static CARD: CardDef = Printed::ArbiterOfKnollridge
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&set_life(
        each_player(),
        Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
    ))])
    .card();
