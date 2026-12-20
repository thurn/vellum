// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Arsonists {2}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! Plainswalk (This creature can't be blocked as long as defending player controls a Plains.)
//! {2}{R}, Sacrifice this creature: Destroy target Scarecrow or Plains.
// End of the generated card header.
// Phase draft 7b89e3a0b0d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoggartArsonists
    .keywords(Keywords::PLAINSWALK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Scarecrow),
                    Filter::Subtype(Subtype::Plains),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
