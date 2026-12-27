// Generated from the card store by `just card header`: notes go below the end marker.
//! Hold at Bay {1}{W}
//! Instant
//!
//! Prevent the next 7 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HoldAtBay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 7))])
    .card();
