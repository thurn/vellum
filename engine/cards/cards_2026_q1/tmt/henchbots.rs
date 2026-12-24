// Generated from the card store by `just card header`: notes go below the end marker.
//! Henchbots {4}
//! Artifact Creature — Robot, 2/3
//!
//! When this creature enters, exile target tapped creature an opponent controls until this creature
//! leaves the battlefield.
// End of the generated card header.
// Provisional (unread 4eb3ff619f6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Henchbots
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Tapped,
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
