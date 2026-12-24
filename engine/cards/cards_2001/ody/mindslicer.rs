// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindslicer {2}{B}{B}
//! Creature — Horror, 4/3
//!
//! When this creature dies, each player discards their hand.
// End of the generated card header.
// Phase draft 82ee1c776990: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindslicer
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&discard_cards(hand_of(&each_player())))],
    )
    .card();
