// Generated from the card store by `just card header`: notes go below the end marker.
//! Chittering Host
//! Creature — Eldrazi Horror, 5/6
//!
//! Haste
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, other creatures you control get +1/+0 and gain menace until end of
//! turn.
// End of the generated card header.
// Provisional (unread 926535ed7a32, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ChitteringHost,
    PrintedShape::ChitteringHost,
    &[Printed::ChitteringHost
        .keywords(Keywords::HASTE.union(Keywords::MENACE))
        .abilities(&[when_enters(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        ))])],
);
