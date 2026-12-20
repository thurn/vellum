// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Clubber {1}{B}{B}
//! Creature — Human Warrior, 2/2
//!
//! When this creature enters, creatures your opponents control get -1/-1 until end of turn.
//! Blitz {2}{B} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Phase draft eef3090448ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightClubber
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{2}{B}"),
        parts: &[],
    }])
    .card();
