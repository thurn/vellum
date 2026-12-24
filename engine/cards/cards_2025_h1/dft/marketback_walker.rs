// Generated from the card store by `just card header`: notes go below the end marker.
//! Marketback Walker {X}{X}
//! Artifact Creature — Construct, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! {4}: Put a +1/+1 counter on this creature.
//! When this creature dies, draw a card for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarketbackWalker
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::PlusOne),
        }),
    ])
    .card();
