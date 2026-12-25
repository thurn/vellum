// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardians of Koilos {5}
//! Artifact Creature — Construct, 4/4
//!
//! When this creature enters, you may return another target historic permanent you control to its
//! owner's hand. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 59421eb27c2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardiansOfKoilos
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Historic]),
            )
            .other(),
        )
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
