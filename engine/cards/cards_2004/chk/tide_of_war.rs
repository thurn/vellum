// Generated from the card store by `just card header`: notes go below the end marker.
//! Tide of War {4}{R}{R}
//! Enchantment
//!
//! Whenever one or more creatures block, flip a coin. If you win the flip, each blocking creature
//! is sacrificed by its controller. If you lose the flip, each blocked creature is sacrificed by
//! its controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TideOfWar
    .abilities(&[
        Ability::triggered(&Trigger::one_or_more_block(vellum_card::Subject::A(
            creature(),
        )))
        .effect(&sequence(&[
            flip_coin(you()),
            // "Each blocking creature" and "each blocked creature" are those there are as the
            // ability resolves.
            if_else(
                if_you_win_the_flip(),
                &sacrifice(permanents(Filter::All(&[creature(), Filter::Blocking]))),
                &sacrifice(permanents(Filter::All(&[creature(), Filter::Blocked]))),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
