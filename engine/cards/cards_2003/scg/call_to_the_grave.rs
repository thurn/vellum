// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to the Grave {4}{B}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player sacrifices a non-Zombie creature of their
//! choice.
//! At the beginning of the end step, if no creatures are on the battlefield, sacrifice this
//! enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToTheGrave
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(
                that_player(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Zombie)),
                ]),
                1,
            ),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
