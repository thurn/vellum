// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest Owl {1}{U}
//! Creature — Bird, 1/2
//!
//! Kicker {4}{U} (You may pay an additional {4}{U} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, tap up to three target permanents.
// End of the generated card header.
// Provisional (unread 17d59cdfa2aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestOwl
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::up_to(3, TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Tap(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
