// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazotep Chancellor {U}{B}
//! Creature — Zombie Wizard, 1/3
//!
//! Whenever you discard a card, you may pay {1}. If you do, amass Zombies 2. (Put two +1/+1
//! counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0
//! black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread b16e5d0f7f32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LazotepChancellor
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &amass(crate::tokens::ZOMBIES, 2)),
        ])),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
