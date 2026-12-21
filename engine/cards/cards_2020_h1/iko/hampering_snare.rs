// Generated from the card store by `just card header`: notes go below the end marker.
//! Hampering Snare {1}{U}
//! Instant
//!
//! Creatures your opponents control get -2/-0 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 44792063b442: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamperingSnare
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
