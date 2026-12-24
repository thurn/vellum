// Generated from the card store by `just card header`: notes go below the end marker.
//! Negate {1}{U}
//! Instant
//!
//! Counter target noncreature spell.
// End of the generated card header.
// Provisional (unread 5a7f817394f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Negate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&counter(target()))])
    .card();
