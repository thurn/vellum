// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajuru Stalwart {2}{G}
//! Creature — Elf Scout Ally, 0/1
//!
//! Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TajuruStalwart
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Paid(PaidAmount::ColorsSpent),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
