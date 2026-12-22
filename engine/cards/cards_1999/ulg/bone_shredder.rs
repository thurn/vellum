// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Shredder {2}{B}
//! Creature — Phyrexian Minion, 1/1
//!
//! Flying
//! Echo {2}{B} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, destroy target nonartifact, nonblack creature.
// End of the generated card header.
// Phase draft 402bd8398d9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneShredder
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::echo(mana("{2}{B}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
