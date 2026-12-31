// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Ski Patrol {1}{R}
//! Creature — Goblin, 1/1
//!
//! {1}{R}: This creature gets +2/+0 and gains flying. Its controller sacrifices it at the beginning
//! of the next end step. Activate only once and only if you control a snow Mountain.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_MOUNTAIN: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Supertypes(Supertypes::SNOW),
        Filter::Subtype(Subtype::Mountain),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GoblinSkiPatrol
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::Indefinite,
                ),
                delay_with(1, this()),
            ]))
            .activate_only_once()
            .only_if(&SNOW_MOUNTAIN),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
