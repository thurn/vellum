// Generated from the card store by `just card header`: notes go below the end marker.
//! Zedruu the Greathearted {1}{U}{R}{W}
//! Legendary Creature — Minotaur Monk, 2/4
//!
//! At the beginning of your upkeep, you gain X life and draw X cards, where X is the number of
//! permanents you own that your opponents control.
//! {U}{R}{W}: Target opponent gains control of target permanent you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZedruuTheGreathearted
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Whose(&Players::EachOpponent),
                        Filter::Owned(&Players::You),
                    ]))),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Whose(&Players::EachOpponent),
                        Filter::Owned(&Players::You),
                    ]))),
                },
            ])),
        Ability::activated(Cost::mana(mana("{U}{R}{W}")))
            .targeting(&[
                TargetSpec::opponent(),
                TargetSpec::permanent(Filter::Whose(&Players::You)),
            ])
            .effect(&modify(
                nth_target(1),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
