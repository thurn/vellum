// Generated from the card store by `just card header`: notes go below the end marker.
//! End-Raze Forerunners {5}{G}{G}{G}
//! Creature — Boar, 7/7
//!
//! Vigilance, trample, haste
//! When this creature enters, other creatures you control get +2/+2 and gain vigilance and trample
//! until end of turn.
// End of the generated card header.
// Provisional (unread d218cebc1d6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndRazeForerunners
    .keywords(
        Keywords::HASTE
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
