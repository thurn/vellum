// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Thopter {7}
//! Artifact Creature — Thopter, 4/4
//!
//! {1}: This creature gets +1/-1 and gains flying until end of turn.
// End of the generated card header.
// Phase draft 969d39757d7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneThopter
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, -1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
