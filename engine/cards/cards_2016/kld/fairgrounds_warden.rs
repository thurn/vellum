// Generated from the card store by `just card header`: notes go below the end marker.
//! Fairgrounds Warden {2}{W}
//! Creature — Dwarf Soldier, 1/3
//!
//! When this creature enters, exile target creature an opponent controls until this creature leaves
//! the battlefield.
// End of the generated card header.
// Provisional (unread 5bf2ae50fb2f, rulings, ui): `just set debt` says what is left to settle.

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
