// Generated from the card store by `just card header`: notes go below the end marker.
//! Shanna, Purifying Blade {G}{W}{U}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Lifelink
//! At the beginning of your end step, you may pay {X}. If you do, draw X cards. X can't be greater
//! than the amount of life you gained this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShannaPurifyingBlade
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay_x_at_most(
                you(),
                mana("{X}"),
                &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            ),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
