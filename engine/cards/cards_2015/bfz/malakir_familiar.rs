// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Familiar {2}{B}
//! Creature — Bat, 2/1
//!
//! Flying, deathtouch
//! Whenever you gain life, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 7d3390b9a10c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalakirFamiliar
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
