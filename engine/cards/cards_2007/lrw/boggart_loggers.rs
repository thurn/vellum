// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Loggers {2}{B}
//! Creature — Goblin Rogue, 2/1
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! {2}{B}, Sacrifice this creature: Destroy target Treefolk or Forest.
// End of the generated card header.
// Phase draft 1b5c7f49fee3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoggartLoggers
    .keywords(Keywords::FORESTWALK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Treefolk),
                    Filter::Subtype(Subtype::Forest),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
