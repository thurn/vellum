// Generated from the card store by `just card header`: notes go below the end marker.
//! Guiding Bolt {2}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater.
//! Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom
//! and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 22651e956d41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuidingBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 2)]))])
    .card();
