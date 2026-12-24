// Generated from the card store by `just card header`: notes go below the end marker.
//! False Summoning {1}{U}
//! Instant
//!
//! Counter target creature spell.
// End of the generated card header.
// Provisional (unread 211d85e2b7f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseSummoning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target()))])
    .card();
