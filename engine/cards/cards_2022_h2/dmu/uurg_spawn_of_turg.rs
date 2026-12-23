// Generated from the card store by `just card header`: notes go below the end marker.
//! Uurg, Spawn of Turg {B}{B}{G}
//! Legendary Creature — Frog Beast, */5
//!
//! Uurg's power is equal to the number of land cards in your graveyard.
//! At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put
//! that card into your graveyard.)
//! {B}{G}, Sacrifice a land: You gain 2 life.
// End of the generated card header.
// Phase draft 5780fa1820b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UurgSpawnOfTurg
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::LAND),
            )))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::activated(Cost::of(
            mana("{B}{G}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .effect(&gain_life(you(), 2)),
    ])
    .card();
