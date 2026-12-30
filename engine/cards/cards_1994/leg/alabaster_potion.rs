// Generated from the card store by `just card header`: notes go below the end marker.
//! Alabaster Potion {X}{W}{W}
//! Instant
//!
//! Choose one —
//! • Target player gains X life.
//! • Prevent the next X damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AlabasterPotion
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::GainLife {
                player: target_player(),
                amount: Amount::X,
            },
            &[TargetSpec::player()],
        ),
        Mode::new(
            &prevent_damage(
                Recipients::target(SpecIx::new(0)),
                Prevention::NextAmount(&Amount::X),
                None,
                PreventSide::To,
                false,
            ),
            &[TargetSpec::any_target()],
        ),
    ]))])
    .card();
