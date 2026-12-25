// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Reaver {3}{B}{R}
//! Creature — Zombie Beast, 3/3
//!
//! Haste; fear (This creature can't be blocked except by artifact creatures and/or black
//! creatures.)
//! Whenever this creature deals combat damage to a player, put a charge counter on it.
//! At the beginning of your end step, this creature deals damage equal to the number of charge
//! counters on it to each opponent.
// End of the generated card header.
// Provisional (unread dcc36590b922, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningReaver
    .keywords(Keywords::FEAR.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Counters(Objects::This, CounterKind::Charge),
            },
        ),
    ])
    .card();
