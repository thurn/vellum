// Generated from the card store by `just card header`: notes go below the end marker.
//! Bandage {W}
//! Instant
//!
//! Prevent the next 1 damage that would be dealt to any target this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Bandage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            prevent_next_damage(Recipients::target(SpecIx::new(0)), 1),
            draw(you(), 1),
        ]))])
    .card();
