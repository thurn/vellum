// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverstrike {3}{W}
//! Instant
//!
//! Destroy target attacking creature. You gain 3 life.
// End of the generated card header.
// Provisional (unread 9d43b556d280, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Silverstrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
