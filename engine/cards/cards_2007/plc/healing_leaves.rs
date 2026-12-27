// Generated from the card store by `just card header`: notes go below the end marker.
//! Healing Leaves {G}
//! Instant
//!
//! Choose one —
//! • Target player gains 3 life.
//! • Prevent the next 3 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HealingLeaves
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&gain_life(target_player(), 3), &[TargetSpec::player()]),
        Mode::new(
            &prevent_next_damage(Recipients::target(SpecIx::new(0)), 3),
            &[TargetSpec::any_target()],
        ),
    ]))])
    .card();
