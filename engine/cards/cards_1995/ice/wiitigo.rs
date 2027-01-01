// Generated from the card store by `just card header`: notes go below the end marker.
//! Wiitigo {3}{G}{G}{G}
//! Creature — Yeti, 0/0
//!
//! This creature enters with six +1/+1 counters on it.
//! At the beginning of your upkeep, put a +1/+1 counter on this creature if it has blocked or been
//! blocked since your last upkeep. Otherwise, remove a +1/+1 counter from it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADD: Effect = add_counters(this(), CounterKind::PlusOne, 1);
static REMOVE: Effect = Effect::Counters(CounterEffect::RemoveCounters {
    objects: this(),
    kind: Some(CounterKind::PlusOne),
    count: Amount::Fixed(1),
    up_to: false,
});

pub static CARD: CardDef = Printed::Wiitigo
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(6),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Is(this(), Filter::BlockedOrBecameBlockedSinceYourLastUpkeep),
            &ADD,
            &REMOVE,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();
