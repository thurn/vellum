// Generated from the card store by `just card header`: notes go below the end marker.
//! Krang, Utrom Warlord {9}
//! Legendary Artifact Creature — Utrom Robot, 9/9
//!
//! Flying, trample, indestructible, haste
//! Other artifact creatures you control have flying, trample, indestructible, and haste.
// End of the generated card header.
// Provisional (unread 7cea290af9ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrangUtromWarlord
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::INDESTRUCTIBLE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[
            Modification::AddKeywords(Keywords::FLYING),
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();
