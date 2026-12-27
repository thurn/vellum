// Generated from the card store by `just card header`: notes go below the end marker.
//! Heron's Grace Champion {2}{G}{W}
//! Creature — Human Knight, 3/3
//!
//! Flash
//! Lifelink
//! When this creature enters, other Humans you control get +1/+1 and gain lifelink until end of
//! turn.
// End of the generated card header.
// Provisional (unread 7a4d74165d8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeronsGraceChampion
    .keywords(Keywords::FLASH.union(Keywords::LIFELINK))
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Human),
        ]))),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
