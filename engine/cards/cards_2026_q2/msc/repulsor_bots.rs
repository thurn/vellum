// Generated from the card store by `just card header`: notes go below the end marker.
//! Repulsor Bots {4}{U}{U}
//! Artifact Creature — Robot Hero, 4/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, return up to two other target artifacts and/or creatures to their
//! owners' hands.
// End of the generated card header.
// Provisional (unread 640a1214304a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepulsorBots
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
