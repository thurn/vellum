// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Miner {1}{R}
//! Creature — Dwarf, 1/2
//!
//! {2}{R}, {T}: Destroy target nonbasic land.
// End of the generated card header.
// Phase draft fce8b8e04a09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenMiner
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
