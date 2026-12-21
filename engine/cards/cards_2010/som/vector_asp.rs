// Generated from the card store by `just card header`: notes go below the end marker.
//! Vector Asp {1}
//! Artifact Creature — Phyrexian Snake, 1/1
//!
//! {B}: This creature gains infect until end of turn. (It deals damage to creatures in the form of
//! -1/-1 counters and to players in the form of poison counters.)
// End of the generated card header.
// Phase draft 45b9c0bf2d55: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VectorAsp
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INFECT)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
