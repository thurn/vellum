// Generated from the card store by `just card header`: notes go below the end marker.
//! Loafing Giant {4}{R}
//! Creature — Giant, 4/6
//!
//! Whenever this creature attacks or blocks, mill a card. If a land card was milled this way,
//! prevent all combat damage this creature would deal this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoafingGiant
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) }).effect(&sequence(
            &[
                mill(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&Objects::Matching(
                            &Objects::Those,
                            Filter::Types(Types::LAND),
                        )),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &prevent_all_combat_damage(this(), PreventSide::By),
                ),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
