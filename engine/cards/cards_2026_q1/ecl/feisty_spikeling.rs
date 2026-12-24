// Generated from the card store by `just card header`: notes go below the end marker.
//! Feisty Spikeling {1}{R/W}
//! Creature — Shapeshifter, 2/1
//!
//! Changeling (This card is every creature type.)
//! During your turn, this creature has first strike.
// End of the generated card header.
// Phase draft 85eb42ec9887: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeistySpikeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
