// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodbond March {2}{B}{G}
//! Enchantment
//!
//! Whenever a player casts a creature spell, each player returns all cards with the same name as
//! that spell from their graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodbondMarch
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::EachPlayer,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &each_player(),
            Filter::SameNameAs(&Objects::TriggeredOn),
        ))),
    ])
    .card();
