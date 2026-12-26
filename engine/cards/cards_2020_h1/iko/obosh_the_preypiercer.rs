// Generated from the card store by `just card header`: notes go below the end marker.
//! Obosh, the Preypiercer {3}{B/R}{B/R}
//! Legendary Creature — Hellion Horror, 3/5
//!
//! Companion — Your starting deck contains only cards with odd mana values and land cards. (If this
//! card is your chosen companion, you may put it into your hand from outside the game for {3} as a
//! sorcery.)
//! If a source you control with an odd mana value would deal damage to a permanent or player, it
//! deals double that damage to that permanent or player instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OboshThePreypiercer
    .abilities(&[
        Ability::companion(&DeckCondition {
            each: Filter::Not(&Filter::Types(Types::LAND)),
            has: mana_value_odd(),
        }),
        Ability::replacing(&damage_times(
            &DamageMatch {
                source: Filter::All(&[Filter::Whose(&Players::You), mana_value_odd()]),
                to: None,
                combat: None,
            },
            2,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
