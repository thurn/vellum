// Generated from the card store by `just card header`: notes go below the end marker.
//! Universal Surveillance {X}{U}{U}{U}
//! Sorcery
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Draw X cards.
// End of the generated card header.
// Phase draft 1b6153e50374: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UniversalSurveillance
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::X,
    })])
    .card();
