// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigadrowse {U}
//! Instant
//!
//! Replicate {U} (When you cast this spell, copy it for each time you paid its replicate cost. You
//! may choose new targets for the copies.)
//! Tap target permanent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gigadrowse
    .casting(&[CastingOption::Replicate {
        cost: mana("{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&Effect::Tap(target())),
    ])
    .card();
