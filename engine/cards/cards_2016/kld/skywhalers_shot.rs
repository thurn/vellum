// Generated from the card store by `just card header`: notes go below the end marker.
//! Skywhaler's Shot {2}{W}
//! Instant
//!
//! Destroy target creature with power 3 or greater. Scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 3115f3be1e59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywhalersShot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(3)]),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 1)]))])
    .card();
