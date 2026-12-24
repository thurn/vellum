// Generated from the card store by `just card header`: notes go below the end marker.
//! Keen Buccaneer {2}{U}
//! Creature — Octopus Pirate, 2/3
//!
//! Vigilance
//! Exhaust — {1}{U}: Draw a card, then discard a card. Put a +1/+1 counter on this creature.
//! (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeenBuccaneer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .exhaust()
        .effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
