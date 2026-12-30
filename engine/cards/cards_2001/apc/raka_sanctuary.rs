// Generated from the card store by `just card header`: notes go below the end marker.
//! Raka Sanctuary {2}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control a white or blue permanent, this enchantment
//! deals 1 damage to target creature. If you control a white permanent and a blue permanent, this
//! enchantment deals 3 damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakaSanctuary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&exists(&permanents(Filter::All(&[
                Filter::Colors(Colors::WHITE.union(Colors::BLUE)),
                Filter::Whose(&Players::You),
            ]))))
            .target(&TargetSpec::creature())
            .effect(&if_else(
                Condition::All(&[
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::WHITE),
                        Filter::Whose(&Players::You),
                    ]))),
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::BLUE),
                        Filter::Whose(&Players::You),
                    ]))),
                ]),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
            )),
    ])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
