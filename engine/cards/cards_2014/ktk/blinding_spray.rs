// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Spray {4}{U}
//! Instant
//!
//! Creatures your opponents control get -4/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e56895f75c00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingSpray
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-4, 0)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
