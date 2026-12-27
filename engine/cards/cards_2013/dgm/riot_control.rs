// Generated from the card store by `just card header`: notes go below the end marker.
//! Riot Control {2}{W}
//! Instant
//!
//! You gain 1 life for each creature your opponents control. Prevent all damage that would be dealt
//! to you this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::RiotControl
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&THEIRS),
        },
        prevent_damage(
            Recipients::Players(you()),
            Prevention::All,
            None,
            PreventSide::To,
            false,
        ),
    ]))])
    .card();
