// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Predators {G}
//! Enchantment
//!
//! When an opponent controls a creature with power 4 or greater, if this permanent is an
//! enchantment, it becomes a 4/4 Beast creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIG_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
    power_at_least(4),
]));

/// "An opponent controls a creature with power 4 or greater".
const OPPONENT_HAS_A_BIG_CREATURE: Condition = exists(&BIG_CREATURES);

pub static CARD: CardDef = Printed::HiddenPredators
    .abilities(&[
        Ability::triggered(&Trigger::state(&OPPONENT_HAS_A_BIG_CREATURE))
            .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Beast),
                ],
                Duration::Indefinite,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
