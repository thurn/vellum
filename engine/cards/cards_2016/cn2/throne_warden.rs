// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne Warden {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! At the beginning of your end step, if you're the monarch, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 1b8140805a40, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroneWarden
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
