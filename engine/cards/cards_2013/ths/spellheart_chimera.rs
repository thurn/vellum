// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellheart Chimera {1}{U}{R}
//! Creature — Chimera, */3
//!
//! Flying, trample
//! Spellheart Chimera's power is equal to the number of instant and sorcery cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread b2303f479372, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellheartChimera
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )))],
    })])
    .card();
