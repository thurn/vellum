// Generated from the card store by `just card header`: notes go below the end marker.
//! Split Up {1}{W}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy all tapped creatures.
//! • Destroy all untapped creatures.
// End of the generated card header.
// Provisional (unread bed700a4abb8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplitUp
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Tapped,
            ]))),
            &[],
        ),
        Mode::new(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Tapped),
            ]))),
            &[],
        ),
    ]))])
    .card();
