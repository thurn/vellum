// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Rupture {2}{W}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! Each planeswalker with one or more loyalty counters on it loses all abilities and is a creature
//! with power and toughness each equal to the number of loyalty counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LOYALTY: Amount = Amount::Counters(Objects::Those, CounterKind::Loyalty);

pub static CARD: CardDef = Printed::SparkRupture
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                with_counter(CounterKind::Loyalty),
            ])),
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetTypes(Types::CREATURE),
                Modification::SetBasePt(&LOYALTY, &LOYALTY),
            ],
            condition: None,
        }),
    ])
    .card();
