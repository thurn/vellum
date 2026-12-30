// Generated from the card store by `just card header`: notes go below the end marker.
//! Necra Sanctuary {2}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control a green or white permanent, target player loses
//! 1 life. If you control a green permanent and a white permanent, that player loses 3 life
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecraSanctuary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&exists(&permanents(Filter::All(&[
                Filter::AnyOf(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::WHITE)]),
                Filter::Whose(&Players::You),
            ]))))
            .target(&TargetSpec::player())
            .effect(&if_else(
                Condition::All(&[
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::GREEN),
                        Filter::Whose(&Players::You),
                    ]))),
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::WHITE),
                        Filter::Whose(&Players::You),
                    ]))),
                ]),
                &lose_life(target_player(), 3),
                &lose_life(target_player(), 1),
            )),
    ])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
