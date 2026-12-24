// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Down {3}{U}
//! Enchantment
//!
//! Whenever you cast an outlaw spell, copy that spell. (Assassins, Mercenaries, Pirates, Rogues,
//! and Warlocks are outlaws. Copies of permanent spells become tokens.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoubleDown
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::OUTLAW))
            .effect(&copy_spell_keeping_targets(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
