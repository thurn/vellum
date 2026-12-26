// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Haze {1}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • All creatures get -2/-2 until end of turn.
//! • Remove two loyalty counters from each planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentHaze
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(creature()),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &remove_counters(
                permanents(Filter::Types(Types::PLANESWALKER)),
                CounterKind::Loyalty,
                2,
            ),
            &[],
        ),
    ]))])
    .card();
