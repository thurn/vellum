// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoarder's Greed {3}{B}
//! Sorcery
//!
//! You lose 2 life and draw two cards, then clash with an opponent. If you win, repeat this
//! process. (Each clashing player reveals the top card of their library, then puts that card on
//! their choice of the top or bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GREED: Effect = sequence(&[
    lose_life(you(), 2),
    draw(you(), 2),
    clash_with_an_opponent(),
]);

pub static CARD: CardDef = Printed::HoardersGreed
    .abilities(&[Ability::spell().effect(&repeat_while(you(), &GREED, &Condition::WonClash))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
