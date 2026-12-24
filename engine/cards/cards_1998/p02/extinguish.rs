// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinguish {1}{U}
//! Instant
//!
//! Counter target sorcery spell.
// End of the generated card header.
// Provisional (unread 64f7840460fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Extinguish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::SORCERY),
        ))
        .effect(&counter(target()))])
    .card();
