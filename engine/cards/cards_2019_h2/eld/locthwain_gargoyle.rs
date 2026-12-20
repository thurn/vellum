// Generated from the card store by `just card header`: notes go below the end marker.
//! Locthwain Gargoyle {1}
//! Artifact Creature — Gargoyle, 0/3
//!
//! {4}: This creature gets +2/+0 and gains flying until end of turn.
// End of the generated card header.
// Phase draft 947d6634bb02: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocthwainGargoyle
    .abilities(
        &[Ability::activated(Cost::mana(mana("{4}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
