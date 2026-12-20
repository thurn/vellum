// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladed Sentinel {4}
//! Artifact Creature — Construct, 2/4
//!
//! {W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Phase draft 01dd424baafb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladedSentinel
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
