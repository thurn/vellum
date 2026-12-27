// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiler of Souls {3}{B}{B}{R}
//! Creature — Demon, 5/5
//!
//! Flying
//! At the beginning of each player's upkeep, that player sacrifices a monocolored creature of their
//! choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefilerOfSouls
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(
                that_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::ColorCount(1)]),
                1,
            ),
        ),
    ])
    .card();
