// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Cavalry {2}{G}
//! Creature — Human Soldier, 1/4
//!
//! {W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Phase draft a6bd918ea0bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarCavalry
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
