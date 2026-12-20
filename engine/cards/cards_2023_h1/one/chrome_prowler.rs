// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Prowler {2}{U}
//! Artifact Creature — Phyrexian Cat, 3/2
//!
//! Flash
//! When this creature enters, tap target creature an opponent controls.
// End of the generated card header.
// Phase draft f9c3b56a7d6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromeProwler
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
