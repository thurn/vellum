// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkness Descends {2}{B}{B}
//! Sorcery
//!
//! Put two -1/-1 counters on each creature.
// End of the generated card header.
// Provisional (unread c6989f9b97a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarknessDescends
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::Types(Types::CREATURE)),
        CounterKind::MinusOne,
        2,
    ))])
    .card();
