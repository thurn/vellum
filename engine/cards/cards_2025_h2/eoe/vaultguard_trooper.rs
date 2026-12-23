// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaultguard Trooper {4}{R}
//! Creature — Kavu Soldier, 5/5
//!
//! At the beginning of your end step, if you control two or more tapped creatures, you may discard
//! your hand. If you do, draw two cards.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control two or more tapped creatures".
const TWO_TAPPED: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::VaultguardTrooper
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&TWO_TAPPED)
            .effect(&sequence(&[
                may(
                    you(),
                    &Effect::Discard {
                        player: you(),
                        count: Amount::Count(&hand_of(&Players::You)),
                    },
                ),
                if_then(if_you_do(), &draw(you(), 2)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
