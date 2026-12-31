// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar Tombs of Aku {2}{B}{B}
//! World Enchantment
//!
//! At the beginning of each player's upkeep, that player may sacrifice a creature of their choice.
//! If that player doesn't, they lose 5 life and you sacrifice this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarTombsOfAku
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                may_pay_cost(
                    that_player(),
                    Cost::part(&CostPart::sacrifice(Filter::Types(Types::CREATURE))),
                ),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[lose_life(that_player(), 5), sacrifice(this())]),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
