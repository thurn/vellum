// Generated from the card store by `just card header`: notes go below the end marker.
//! Change the Equation {1}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell with mana value 2 or less.
//! • Counter target red or green spell with mana value 6 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChangeTheEquation
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(TargetKind::Spell, mana_value_at_most(2))],
        ),
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Colors(Colors::RED), mana_value_at_most(6)]),
                    Filter::All(&[Filter::Colors(Colors::GREEN), mana_value_at_most(6)]),
                ]),
            )],
        ),
    ]))])
    .card();
