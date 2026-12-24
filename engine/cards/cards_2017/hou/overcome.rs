// Generated from the card store by `just card header`: notes go below the end marker.
//! Overcome {3}{G}{G}
//! Sorcery
//!
//! Creatures you control get +2/+2 and gain trample until end of turn. (Each of those creatures can
//! deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 97650f0d9cd7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overcome
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
