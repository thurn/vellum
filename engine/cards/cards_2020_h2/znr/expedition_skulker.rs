// Generated from the card store by `just card header`: notes go below the end marker.
//! Expedition Skulker {1}{B}
//! Creature — Vampire Rogue, 2/2
//!
//! This creature has deathtouch as long as you control another Rogue. (Any amount of damage it
//! deals to a creature is enough to destroy it.)
// End of the generated card header.
// Phase draft dfe0fcd6d993: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpeditionSkulker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Rogue),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
