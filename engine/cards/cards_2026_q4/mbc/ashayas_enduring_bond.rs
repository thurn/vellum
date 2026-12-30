// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashaya's Enduring Bond {1}{R}{G}
//! Legendary Sorcery
//!
//! (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
//! Discover X, where X is the amount of mana spent to cast this spell. (Exile cards from the top of
//! your library until you exile a nonland card with that mana value or less. Cast it without paying
//! its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
//! Ashaya's Enduring Bond can be your commander.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshayasEnduringBond
    .abilities(&[
        Ability::spell().effect(&discover(Amount::Paid(PaidAmount::ManaSpent(
            Objects::This,
        )))),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
