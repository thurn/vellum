// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefly Swarm {B}
//! Creature — Phyrexian Insect, 1/1
//!
//! Flying
//! {B}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft cb01df431235: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleflySwarm
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
