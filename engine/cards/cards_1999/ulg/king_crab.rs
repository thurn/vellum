// Generated from the card store by `just card header`: notes go below the end marker.
//! King Crab {4}{U}{U}
//! Creature — Crab, 4/5
//!
//! {1}{U}, {T}: Put target green creature on top of its owner's library.
// End of the generated card header.
// Phase draft aa5f76cf46ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingCrab
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
