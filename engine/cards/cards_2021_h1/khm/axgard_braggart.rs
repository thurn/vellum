// Generated from the card store by `just card header`: notes go below the end marker.
//! Axgard Braggart {3}{W}
//! Creature — Dwarf Warrior, 3/3
//!
//! Boast — {1}{W}: Untap this creature. Put a +1/+1 counter on it. (Activate only if this creature
//! attacked this turn and only once each turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AxgardBraggart
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .effect(&sequence(&[
            Effect::Untap(this()),
            add_counters(those(), CounterKind::PlusOne, 1),
        ]))
        .boast()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
