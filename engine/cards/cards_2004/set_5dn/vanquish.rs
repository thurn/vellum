// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanquish {2}{W}
//! Instant
//!
//! Destroy target blocking creature.
// End of the generated card header.
// Provisional (unread 0149b955d815, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vanquish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&destroy(target()))])
    .card();
