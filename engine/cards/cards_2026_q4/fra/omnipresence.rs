// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnipresence {5}{G}{G}{G}
//! Enchantment
//!
//! You may cast spells with mana value less than or equal to the number of creatures you control
//! from your hand without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of creatures you control": the caster's, who is "you".
const CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::ThatPlayer),
])));

pub static CARD: CardDef = Printed::Omnipresence
    .abilities(&[Ability::rule_change(&RuleChange::cast_without_paying(
        Players::You,
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&CREATURES),
        ),
        Some(Zone::Hand),
    ))])
    .card();
