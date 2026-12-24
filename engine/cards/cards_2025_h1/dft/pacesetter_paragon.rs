// Generated from the card store by `just card header`: notes go below the end marker.
//! Pacesetter Paragon {2}{R}
//! Creature — Human Pilot, 2/3
//!
//! Exhaust — {2}{R}: Put a +1/+1 counter on this creature. It gains double strike until end of
//! turn. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PacesetterParagon
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .exhaust()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
