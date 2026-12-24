// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Giant {3}{R}
//! Creature — Giant, 5/3
//!
//! At the beginning of your upkeep, this creature deals 2 damage to each other creature you
//! control.
// End of the generated card header.
// Provisional (unread 784fe97a4869, rulings, ui): `just set debt` says what is left to settle.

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
