// Generated from the card store by `just card header`: notes go below the end marker.
//! Towering Thunderfist {4}{R}
//! Creature — Giant Soldier, 4/4
//!
//! {W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Phase draft bb7b2473603c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToweringThunderfist
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
