// Generated from the card store by `just card header`: notes go below the end marker.
//! War Effort {3}{R}
//! Enchantment
//!
//! Creatures you control get +1/+0.
//! Whenever you attack, create a 1/1 red Warrior creature token that's tapped and attacking.
//! Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::WarEffort
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            create_attacking_tokens(Players::You, &WARRIOR, 1, Players::EachOpponent),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
