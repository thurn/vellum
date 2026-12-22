// Generated from the card store by `just card header`: notes go below the end marker.
//! Avalanche Riders {3}{R}
//! Creature — Human Nomad, 2/2
//!
//! Haste
//! Echo {3}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, destroy target land.
// End of the generated card header.
// Phase draft c637add0b36d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvalancheRiders
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::echo(mana("{3}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
    ])
    .card();
