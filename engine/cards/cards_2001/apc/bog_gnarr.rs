// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Gnarr {4}{G}
//! Creature — Beast, 2/2
//!
//! Whenever a player casts a black spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 1aaaf8f6a470: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogGnarr
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::BLACK),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
