// Generated from the card store by `just card header`: notes go below the end marker.
//! Perfected Theory {U}
//! Instant
//!
//! Choose one —
//! • Target creature has base power and toughness 1/1 until end of turn.
//! • Target creature has base power and toughness 4/5 until end of turn.
// End of the generated card header.
// Provisional (unread 1591d58375a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerfectedTheory
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(1),
                    &Amount::Fixed(1),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(4),
                    &Amount::Fixed(5),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
