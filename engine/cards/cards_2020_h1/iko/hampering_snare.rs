// Generated from the card store by `just card header`: notes go below the end marker.
//! Hampering Snare {1}{U}
//! Instant
//!
//! Creatures your opponents control get -2/-0 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 44792063b442, rulings, ui): `just set debt` says what is left to settle.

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
