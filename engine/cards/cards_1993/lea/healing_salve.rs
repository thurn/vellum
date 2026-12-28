// Generated from the card store by `just card header`: notes go below the end marker.
//! Healing Salve {W}
//! Instant
//!
//! Choose one —
//! • Target player gains 3 life.
//! • Prevent the next 3 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealingSalve
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&gain_life(target_player(), 3), &[TargetSpec::player()]),
        Mode::new(
            &prevent_next_damage_to_any_target(3),
            &[TargetSpec::any_target()],
        ),
    ]))])
    .card();
