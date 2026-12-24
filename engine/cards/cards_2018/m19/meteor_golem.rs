// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Golem {7}
//! Artifact Creature — Golem, 3/3
//!
//! When this creature enters, destroy target nonland permanent an opponent controls.
// End of the generated card header.
// Provisional (unread 18eea90006ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeteorGolem
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
