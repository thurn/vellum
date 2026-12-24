// Generated from the card store by `just card header`: notes go below the end marker.
//! Feisty Spikeling {1}{R/W}
//! Creature — Shapeshifter, 2/1
//!
//! Changeling (This card is every creature type.)
//! During your turn, this creature has first strike.
// End of the generated card header.
// Provisional (unread 85eb42ec9887, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeistySpikeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
