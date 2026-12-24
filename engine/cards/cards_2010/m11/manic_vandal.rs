// Generated from the card store by `just card header`: notes go below the end marker.
//! Manic Vandal {2}{R}
//! Creature — Human Warrior, 2/2
//!
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Provisional (unread 6a1f68143eef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManicVandal
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
