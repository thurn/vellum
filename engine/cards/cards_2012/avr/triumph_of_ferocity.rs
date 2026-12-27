// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumph of Ferocity {2}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, draw a card if you control the creature with the greatest power
//! or tied for the greatest power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAS_THE_GREATEST: Condition = exists(&permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Stat {
        stat: Stat::Power,
        cmp: Comparison::AtLeast,
        value: StatValue::Amount(&Amount::Greatest(Stat::Power, &permanents(creature()))),
    },
])));

const UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::You);

pub static CARD: CardDef = Printed::TriumphOfFerocity
    .abilities(&[Ability::triggered(&UPKEEP).effect(&if_then(HAS_THE_GREATEST, &draw(you(), 1)))])
    .card();
