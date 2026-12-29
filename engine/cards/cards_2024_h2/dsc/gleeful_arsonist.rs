// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleeful Arsonist {2}{R}
//! Creature — Human Wizard, 1/2
//!
//! Whenever an opponent casts a noncreature spell, this creature deals damage equal to its power to
//! that player.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GleefulArsonist
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Power(Objects::This),
            },
        ),
        Ability::undying(),
    ])
    .card();
