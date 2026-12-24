// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Legion Duelist {1}{W}
//! Creature — Vampire Soldier, 2/2
//!
//! Vigilance
//! Whenever one or more +1/+1 counters are put on this creature, draw a card. This ability triggers
//! only once each turn.
// End of the generated card header.
// Provisional (unread 7305589332c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskLegionDuelist
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This).batched()
        },
    )
    .triggers_once_each_turn()
    .effect(&draw(you(), 1))])
    .card();
