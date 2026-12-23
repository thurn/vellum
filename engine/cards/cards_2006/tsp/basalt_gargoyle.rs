// Generated from the card store by `just card header`: notes go below the end marker.
//! Basalt Gargoyle {2}{R}
//! Creature — Gargoyle, 3/2
//!
//! Flying
//! Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {R}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 4490d33f36c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasaltGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::echo(mana("{2}{R}")),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
