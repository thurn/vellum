// Generated from the card store by `just card header`: notes go below the end marker.
//! Bewildering Blizzard {4}{U}{U}
//! Instant
//!
//! Draw three cards. Creatures your opponents control get -3/-0 until end of turn.
// End of the generated card header.
// Provisional (unread fe552dc4cf39, rulings, ui): `just set debt` says what is left to settle.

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
