// Generated from the card store by `just card header`: notes go below the end marker.
//! Crisis of Conscience {4}{W}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy all tokens.
//! • Destroy all nonland, nontoken permanents.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrisisOfConscience
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&destroy(permanents(Filter::Token)), &[]),
        Mode::new(
            &destroy(permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Not(&Filter::Token),
            ]))),
            &[],
        ),
    ]))])
    .card();
