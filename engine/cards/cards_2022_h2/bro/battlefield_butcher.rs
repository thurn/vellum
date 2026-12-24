// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Butcher {2}{B}
//! Creature — Human Soldier, 1/4
//!
//! {5}, {T}: Each opponent loses 2 life. This ability costs {1} less to activate for each creature
//! card in your graveyard.
// End of the generated card header.
// Phase draft af93b5ccfe84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldButcher
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )))
            .effect(&lose_life(each_opponent(), 2))],
    )
    .card();
