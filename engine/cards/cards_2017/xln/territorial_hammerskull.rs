// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Hammerskull {2}{W}
//! Creature — Dinosaur, 2/3
//!
//! Whenever this creature attacks, tap target creature an opponent controls.
// End of the generated card header.
// Phase draft d6a044c9f283: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialHammerskull
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
