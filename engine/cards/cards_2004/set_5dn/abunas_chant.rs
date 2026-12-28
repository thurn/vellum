// Generated from the card store by `just card header`: notes go below the end marker.
//! Abuna's Chant {3}{W}
//! Instant
//!
//! Choose one —
//! • You gain 5 life.
//! • Prevent the next 5 damage that would be dealt to target creature this turn.
//! Entwine {2} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbunasChant
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&gain_life(you(), 5), &[]),
        Mode::new(
            &prevent_next_damage(Recipients::Permanents(target()), 5),
            &[TargetSpec::creature()],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}"),
        parts: &[],
    }])
    .card();
