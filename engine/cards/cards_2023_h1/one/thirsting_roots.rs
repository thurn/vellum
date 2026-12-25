// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirsting Roots {G}
//! Sorcery
//!
//! Choose one —
//! • Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! • Proliferate. (Choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirstingRoots
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
            &[],
        ),
        Mode::new(&Effect::Proliferate, &[]),
    ]))])
    .card();
