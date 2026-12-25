// Generated from the card store by `just card header`: notes go below the end marker.
//! One with the Machine {3}{U}
//! Sorcery
//!
//! Draw cards equal to the greatest mana value among artifacts you control.
// End of the generated card header.
// Provisional (unread d0b5c280c80c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneWithTheMachine
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Greatest(
            Stat::ManaValue,
            &permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
        ),
    })])
    .card();
