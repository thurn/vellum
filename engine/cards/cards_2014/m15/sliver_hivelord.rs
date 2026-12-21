// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliver Hivelord {W}{U}{B}{R}{G}
//! Legendary Creature — Sliver, 5/5
//!
//! Sliver creatures you control have indestructible. (Damage and effects that say "destroy" don't
//! destroy them.)
// End of the generated card header.
// Phase draft 3767ab28db91: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliverHivelord
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
