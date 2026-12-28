// Generated from the card store by `just card header`: notes go below the end marker.
//! Recuperate {3}{W}
//! Instant
//!
//! Choose one —
//! • You gain 6 life.
//! • Prevent the next 6 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Recuperate
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&gain_life(you(), 6), &[]),
        Mode::new(
            &prevent_next_damage(Recipients::Permanents(target()), 6),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
