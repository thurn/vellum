// Generated from the card store by `just card header`: notes go below the end marker.
//! Atomize {2}{B}{G}
//! Instant
//!
//! Destroy target nonland permanent. Proliferate. (Choose any number of permanents and/or players,
//! then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 291ea49373bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Atomize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[destroy(target()), Effect::Proliferate]))])
    .card();
