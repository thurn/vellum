// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoneshaker Shaman {2}{R}
//! Creature — Human Shaman, 1/1
//!
//! At the beginning of each player's end step, that player sacrifices an untapped land of their
//! choice.
// End of the generated card header.
// Provisional (unread df2124ba0c8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneshakerShaman
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &sacrifice_chosen(
                that_player(),
                Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Tapped)]),
                1,
            ),
        ),
    ])
    .card();
