// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormwild Capridor {2}{W}
//! Creature — Bird Goat, 1/3
//!
//! Flying
//! If noncombat damage would be dealt to this creature, prevent that damage. Put a +1/+1 counter on
//! this creature for each 1 damage prevented this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormwildCapridor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::prevents_noncombat_damage_for_counters(CounterKind::PlusOne),
    )])
    .card();
