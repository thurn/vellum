// Generated from the card store by `just card header`: notes go below the end marker.
//! Iceridge Serpent {4}{U}
//! Creature — Serpent, 3/3
//!
//! When this creature enters, return target creature an opponent controls to its owner's hand.
// End of the generated card header.
// Phase draft 8d6b479fd838: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceridgeSerpent
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
