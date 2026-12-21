// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilderness Elemental {1}{R}{G}
//! Creature — Elemental, */3
//!
//! Trample
//! Wilderness Elemental's power is equal to the number of nonbasic lands your opponents control.
// End of the generated card header.
// Phase draft 922f1f1280ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildernessElemental
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::EachOpponent),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ]))))],
    })])
    .card();
