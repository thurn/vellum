// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthshaker Giant {4}{G}{G}
//! Creature — Giant Druid, 6/6
//!
//! Trample
//! When this creature enters, other creatures you control get +3/+3 and gain trample until end of
//! turn.
// End of the generated card header.
// Provisional (unread 964af50d337b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthshakerGiant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[
            Modification::ModifyPt(3, 3),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
