// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleetwheel Cruiser {4}
//! Artifact — Vehicle, 5/3
//!
//! Trample, haste
//! When this Vehicle enters, it becomes an artifact creature until end of turn.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread d9ca837100c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetwheelCruiser
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        when_enters(&modify(
            this(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::crew(2),
    ])
    .card();
