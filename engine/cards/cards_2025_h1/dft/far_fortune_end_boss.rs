// Generated from the card store by `just card header`: notes go below the end marker.
//! Far Fortune, End Boss {2}{B}{R}
//! Legendary Creature — Human Mercenary, 4/5
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Whenever you attack, Far Fortune deals 1 damage to each opponent.
//! Max speed — If a source you control would deal damage to an opponent or a permanent an opponent
//! controls, it deals that much damage plus 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarFortuneEndBoss
    .abilities(&[
        Ability::start_your_engines(),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::max_speed(Ability::replacing(&damage_plus(
            &DamageMatch {
                source: yours(),
                to: Some(Recipients::Both(
                    Players::EachOpponent,
                    permanents(Filter::Whose(&Players::EachOpponent)),
                )),
                combat: None,
            },
            1,
        ))),
    ])
    .card();
