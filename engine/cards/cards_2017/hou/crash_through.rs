// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash Through {R}
//! Sorcery
//!
//! Creatures you control gain trample until end of turn. (Each of those creatures can deal excess
//! combat damage to the player or planeswalker it's attacking.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 22654ca4122c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashThrough
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
