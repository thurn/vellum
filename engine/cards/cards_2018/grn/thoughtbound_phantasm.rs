// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtbound Phantasm {U}
//! Creature — Spirit, 2/2
//!
//! Defender
//! Whenever you surveil, put a +1/+1 counter on this creature.
//! As long as this creature has three or more +1/+1 counters on it, it can attack as though it
//! didn't have defender.
// End of the generated card header.
// Provisional (unread c3355a7b7a44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtboundPhantasm
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::surveils(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .card();
