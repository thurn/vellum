// Generated from the card store by `just card header`: notes go below the end marker.
//! Firefly {3}{R}
//! Creature — Insect, 1/1
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 383333dc2a5f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Firefly
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
