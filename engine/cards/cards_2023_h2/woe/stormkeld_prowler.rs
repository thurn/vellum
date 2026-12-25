// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormkeld Prowler {1}{U}
//! Creature — Human Rogue, 2/1
//!
//! Whenever you cast a spell with mana value 5 or greater, put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread 16dffd3bf310, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormkeldProwler
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, mana_value_at_least(5)) },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();
