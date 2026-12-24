// Generated from the card store by `just card header`: notes go below the end marker.
//! Perplexing Test {3}{U}{U}
//! Instant
//!
//! Choose one —
//! • Return all creature tokens to their owners' hands.
//! • Return all nontoken creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread 7ff11d13c368, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerplexingTest
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Token,
            ]))),
            &[],
        ),
        Mode::new(
            &return_to_hand(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
            ]))),
            &[],
        ),
    ]))])
    .card();
