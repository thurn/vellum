// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Giant {3}{R}
//! Creature — Giant, 5/3
//!
//! At the beginning of your upkeep, this creature deals 2 damage to each other creature you
//! control.
// End of the generated card header.
// Phase draft 784fe97a4869: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderGiant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])))),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
