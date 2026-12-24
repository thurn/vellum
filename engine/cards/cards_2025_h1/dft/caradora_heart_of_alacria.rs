// Generated from the card store by `just card header`: notes go below the end marker.
//! Caradora, Heart of Alacria {2}{G}{W}
//! Legendary Creature — Human Knight, 4/2
//!
//! When Caradora enters, you may search your library for a Mount or Vehicle card, reveal it, put it
//! into your hand, then shuffle.
//! If one or more +1/+1 counters would be put on a creature or Vehicle you control, that many plus
//! one +1/+1 counters are put on it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaradoraHeartOfAlacria
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                Found::RevealToHand,
            ),
        )),
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                Filter::Whose(&Players::You),
            ]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
    ])
    .card();
