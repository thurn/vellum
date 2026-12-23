// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America's Motorcycle {1}{R}
//! Artifact — Vehicle, 3/1
//!
//! Flash
//! When this Vehicle enters, target creature or Vehicle gets +2/+0 until end of turn.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 05eacf584fd1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainAmericasMotorcycle
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::crew(1),
    ])
    .card();
