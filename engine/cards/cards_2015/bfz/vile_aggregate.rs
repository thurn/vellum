// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Aggregate {2}{R}
//! Creature — Eldrazi Drone, */5
//!
//! Devoid (This card has no color.)
//! Vile Aggregate's power is equal to the number of colorless creatures you control.
//! Trample
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VileAggregate
    .keywords(Keywords::DEVOID.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colorless,
            ]))))],
        }),
        Ability::INGEST,
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();
