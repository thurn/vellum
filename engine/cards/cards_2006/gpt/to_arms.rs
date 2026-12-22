// Generated from the card store by `just card header`: notes go below the end marker.
//! To Arms! {1}{W}
//! Instant
//!
//! Untap all creatures you control.
//! Draw a card.
// End of the generated card header.
// Phase draft 2b6331b1e9e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
