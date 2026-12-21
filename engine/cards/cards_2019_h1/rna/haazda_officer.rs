// Generated from the card store by `just card header`: notes go below the end marker.
//! Haazda Officer {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! When this creature enters, target creature you control gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 7f18da98f3fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaazdaOfficer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
