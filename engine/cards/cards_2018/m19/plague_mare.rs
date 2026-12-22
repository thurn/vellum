// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Mare {1}{B}{B}
//! Creature — Nightmare Horse, 2/2
//!
//! This creature can't be blocked by white creatures.
//! When this creature enters, creatures your opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 53423bf137d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueMare
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Colors(Colors::WHITE)),
        )),
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
