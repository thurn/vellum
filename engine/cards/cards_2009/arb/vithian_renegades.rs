// Generated from the card store by `just card header`: notes go below the end marker.
//! Vithian Renegades {1}{R}{G}
//! Creature — Human Shaman, 3/2
//!
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Provisional (unread 7ca95d970958, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VithianRenegades
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
