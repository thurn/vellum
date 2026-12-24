// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix Pledgemage {1}{G/U}{G/U}
//! Creature — Merfolk Druid, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 3bcae867c97c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuandrixPledgemage
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
