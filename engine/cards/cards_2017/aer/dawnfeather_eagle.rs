// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnfeather Eagle {4}{W}
//! Creature — Bird, 3/3
//!
//! Flying
//! When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 11aba801d5ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnfeatherEagle
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
