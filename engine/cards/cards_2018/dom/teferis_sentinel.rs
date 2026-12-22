// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Sentinel {5}
//! Artifact Creature — Golem, 2/6
//!
//! As long as you control a Teferi planeswalker, this creature gets +4/+0.
// End of the generated card header.
// Phase draft 5d2f92aba05c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisSentinel
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Teferi),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(4, 0)],
    })])
    .card();
