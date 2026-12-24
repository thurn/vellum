// Generated from the card store by `just card header`: notes go below the end marker.
//! Crux of Fate {3}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • Destroy all Dragon creatures.
//! • Destroy all non-Dragon creatures.
// End of the generated card header.
// Provisional (unread fdd62fae8445, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruxOfFate
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dragon),
            ]))),
            &[],
        ),
        Mode::new(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Dragon)),
            ]))),
            &[],
        ),
    ]))])
    .card();
