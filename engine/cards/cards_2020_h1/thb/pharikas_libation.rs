// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharika's Libation {2}{B}
//! Instant
//!
//! Choose one —
//! • Target opponent sacrifices a creature of their choice.
//! • Target opponent sacrifices an enchantment of their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PharikasLibation
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &sacrifice_chosen(target_player(), Filter::Types(Types::ENCHANTMENT), 1),
            &[TargetSpec::opponent()],
        ),
    ]))])
    .card();
