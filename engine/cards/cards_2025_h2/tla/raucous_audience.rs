// Generated from the card store by `just card header`: notes go below the end marker.
//! Raucous Audience {1}{G}
//! Creature — Human Citizen, 2/1
//!
//! {T}: Add {G}. If you control a creature with power 4 or greater, add {G}{G} instead.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_LARGE_CREATURE: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::RaucousAudience
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::If {
                condition: &CONTROLS_LARGE_CREATURE,
                then: &Amount::Fixed(2),
                otherwise: &Amount::Fixed(1),
            },
        )],
    )])
    .card();
