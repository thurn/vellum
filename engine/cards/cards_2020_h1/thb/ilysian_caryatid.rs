// Generated from the card store by `just card header`: notes go below the end marker.
//! Ilysian Caryatid {1}{G}
//! Creature — Plant, 1/1
//!
//! {T}: Add one mana of any color. If you control a creature with power 4 or greater, add two mana
//! of any one color instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_LARGE_CREATURE: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        power_at_least(4),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::IlysianCaryatid
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::If {
            condition: &CONTROLS_LARGE_CREATURE,
            then: &Amount::Fixed(2),
            otherwise: &Amount::Fixed(1),
        })],
    )])
    .card();
