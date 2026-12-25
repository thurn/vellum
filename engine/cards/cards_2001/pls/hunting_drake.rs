// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunting Drake {4}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! When this creature enters, put target red or green creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread faf84de4bc7f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntingDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
