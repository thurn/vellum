// Generated from the card store by `just card header`: notes go below the end marker.
//! Brawn, Amadeus Cho {1}{G/U}
//! Legendary Creature — Gamma Scientist Hero, 1/1
//!
//! When Brawn enters, draw a card.
//! Power-up — {4}{G/U}: Put a +1/+1 counter on Brawn for each card in your hand. (Activate each
//! power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrawnAmadeusCho
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{G/U}{4}")))
            .power_up()
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
