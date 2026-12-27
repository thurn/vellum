// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Cerberus {4}{R}
//! Creature — Dog, 4/3
//!
//! {5}{R}{R}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it
//! becomes monstrous.)
//! When this creature becomes monstrous, it deals 2 damage to each opponent and each creature they
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildfireCerberus
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{R}{R}"))).effect(&monstrosity(1)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS).effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_opponent(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ),
            amount: Amount::Fixed(2),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
