// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobblefiend {1}{R}
//! Creature — Devil, 2/1
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! {1}, Sacrifice another creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 66e3f812ce65, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hobblefiend
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
