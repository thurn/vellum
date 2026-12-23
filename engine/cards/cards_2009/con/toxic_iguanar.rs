// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Iguanar {R}
//! Creature — Lizard, 1/1
//!
//! This creature has deathtouch as long as you control a green permanent. (Any amount of damage a
//! creature with deathtouch deals to a creature is enough to destroy it.)
// End of the generated card header.
// Phase draft 323d848e2250: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToxicIguanar
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::GREEN),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
