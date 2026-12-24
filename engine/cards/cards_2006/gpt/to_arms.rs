// Generated from the card store by `just card header`: notes go below the end marker.
//! To Arms! {1}{W}
//! Instant
//!
//! Untap all creatures you control.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 2b6331b1e9e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToArms
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        draw(you(), 1),
    ]))])
    .card();
