// Generated from the card store by `just card header`: notes go below the end marker.
//! Flashfreeze {1}{U}
//! Instant
//!
//! Counter target red or green spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flashfreeze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::GREEN)]),
        ))
        .effect(&counter(target()))])
    .card();
