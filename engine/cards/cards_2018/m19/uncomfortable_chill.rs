// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncomfortable Chill {2}{U}
//! Instant
//!
//! Creatures your opponents control get -2/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft b9433afdd0de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncomfortableChill
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
