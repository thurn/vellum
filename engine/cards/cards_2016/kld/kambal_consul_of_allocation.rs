// Generated from the card store by `just card header`: notes go below the end marker.
//! Kambal, Consul of Allocation {1}{W}{B}
//! Legendary Creature — Human Advisor, 2/3
//!
//! Whenever an opponent casts a noncreature spell, that player loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 3114d1378450, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KambalConsulOfAllocation
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature())).effect(
            &sequence(&[lose_life(that_player(), 2), gain_life(you(), 2)]),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
