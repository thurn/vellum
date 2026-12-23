// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Crusader {4}{B}
//! Creature — Vampire Knight, 4/3
//!
//! Lifelink
//! This creature has haste as long as you control another Vampire.
// End of the generated card header.
// Phase draft df62ecba17d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovCrusader
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
