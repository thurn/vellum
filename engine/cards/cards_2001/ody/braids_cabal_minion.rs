// Generated from the card store by `just card header`: notes go below the end marker.
//! Braids, Cabal Minion {2}{B}{B}
//! Legendary Creature — Human Minion, 2/2
//!
//! At the beginning of each player's upkeep, that player sacrifices an artifact, creature, or land
//! of their choice.
// End of the generated card header.
// Provisional (unread fad41da938f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraidsCabalMinion
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(
                that_player(),
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
                1,
            ),
        ),
    ])
    .card();
