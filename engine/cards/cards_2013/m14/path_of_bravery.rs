// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of Bravery {2}{W}
//! Enchantment
//!
//! As long as your life total is greater than or equal to your starting life total, creatures you
//! control get +1/+1.
//! Whenever one or more creatures you control attack, you gain life equal to the number of
//! attacking creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathOfBravery
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::StartingLife(Players::You),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Types(Types::CREATURE),
                    Declared::at_least(1),
                )
            },
        )
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
