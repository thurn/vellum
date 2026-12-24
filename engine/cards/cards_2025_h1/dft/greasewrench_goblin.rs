// Generated from the card store by `just card header`: notes go below the end marker.
//! Greasewrench Goblin {R}
//! Creature — Goblin Artificer, 2/1
//!
//! Exhaust — {2}{R}: Discard up to two cards, then draw that many cards. Put a +1/+1 counter on
//! this creature. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreasewrenchGoblin
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .exhaust()
        .effect(&sequence(&[
            discard_up_to(you(), 2),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
