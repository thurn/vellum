// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribute to the World Tree {G}{G}{G}
//! Enchantment
//!
//! Whenever a creature you control enters, draw a card if its power is 3 or greater. Otherwise, put
//! two +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TributeToTheWorldTree
    .abilities(&[Ability::triggered(&YOUR_CREATURE_ENTERS).effect(&if_else(
        Condition::Is(that_card(), power_at_least(3)),
        &draw(you(), 1),
        &add_counters(that_card(), CounterKind::PlusOne, 2),
    ))])
    .card();
