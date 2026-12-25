// Generated from the card store by `just card header`: notes go below the end marker.
//! Subjugator Angel {4}{W}{W}
//! Creature — Angel, 4/3
//!
//! Flying
//! When this creature enters, tap all creatures your opponents control.
// End of the generated card header.
// Provisional (unread 28bb9067c0cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubjugatorAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::Tap(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]))))])
    .card();
