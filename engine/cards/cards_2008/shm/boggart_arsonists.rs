// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Arsonists {2}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! Plainswalk (This creature can't be blocked as long as defending player controls a Plains.)
//! {2}{R}, Sacrifice this creature: Destroy target Scarecrow or Plains.
// End of the generated card header.
// Provisional (unread 7b89e3a0b0d6, rulings, ui): `just set debt` says what is left to settle.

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
