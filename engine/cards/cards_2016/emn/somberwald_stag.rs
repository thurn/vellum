// Generated from the card store by `just card header`: notes go below the end marker.
//! Somberwald Stag {3}{G}{G}
//! Creature — Elk, 4/3
//!
//! When this creature enters, you may have it fight target creature you don't control.
// End of the generated card header.
// Provisional (unread 87c6897387c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SomberwaldStag
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&may(you(), &fight(this(), target())))])
    .card();
