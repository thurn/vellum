// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncomfortable Chill {2}{U}
//! Instant
//!
//! Creatures your opponents control get -2/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread b9433afdd0de, rulings, ui): `just set debt` says what is left to settle.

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
