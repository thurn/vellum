// Generated from the card store by `just card header`: notes go below the end marker.
//! Serendib Djinn {2}{U}{U}
//! Creature — Djinn, 5/6
//!
//! Flying
//! At the beginning of your upkeep, sacrifice a land. If you sacrifice an Island this way, this
//! creature deals 3 damage to you.
//! When you control no lands, sacrifice this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerendibDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
            if_then(
                Condition::Is(sacrificed(), Filter::Subtype(Subtype::Island)),
                &Effect::DealDamage {
                    to: Recipients::Players(you()),
                    amount: Amount::Fixed(3),
                },
            ),
        ])),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
