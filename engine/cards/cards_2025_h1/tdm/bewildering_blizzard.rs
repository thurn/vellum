// Generated from the card store by `just card header`: notes go below the end marker.
//! Bewildering Blizzard {4}{U}{U}
//! Instant
//!
//! Draw three cards. Creatures your opponents control get -3/-0 until end of turn.
// End of the generated card header.
// Phase draft fe552dc4cf39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BewilderingBlizzard
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
