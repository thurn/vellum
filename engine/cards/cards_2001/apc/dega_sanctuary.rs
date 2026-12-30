// Generated from the card store by `just card header`: notes go below the end marker.
//! Dega Sanctuary {2}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control a black or red permanent, you gain 2 life. If
//! you control a black permanent and a red permanent, you gain 4 life instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DegaSanctuary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&exists(&permanents(Filter::All(&[
                Filter::Colors(Colors::BLACK.union(Colors::RED)),
                Filter::Whose(&Players::You),
            ]))))
            .effect(&if_else(
                Condition::All(&[
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::BLACK),
                        Filter::Whose(&Players::You),
                    ]))),
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::RED),
                        Filter::Whose(&Players::You),
                    ]))),
                ]),
                &gain_life(you(), 4),
                &gain_life(you(), 2),
            )),
    ])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
