// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptothrall {4}
//! Artifact Creature — Construct, 3/3
//!
//! Protector — Other artifact creatures you control have hexproof.
// End of the generated card header.
// Provisional (unread e4b851be7c59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cryptothrall
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Protector")])
    .card();
