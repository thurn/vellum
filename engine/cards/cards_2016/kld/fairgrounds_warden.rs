// Generated from the card store by `just card header`: notes go below the end marker.
//! Fairgrounds Warden {2}{W}
//! Creature — Dwarf Soldier, 1/3
//!
//! When this creature enters, exile target creature an opponent controls until this creature leaves
//! the battlefield.
// End of the generated card header.
// Phase draft 5bf2ae50fb2f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FairgroundsWarden
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
