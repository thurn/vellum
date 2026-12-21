// Generated from the card store by `just card header`: notes go below the end marker.
//! Suffocating Fumes {2}{B}
//! Instant
//!
//! Creatures your opponents control get -1/-1 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft b56db6f64c05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuffocatingFumes
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
