// Generated from the card store by `just card header`: notes go below the end marker.
//! Protection of the Hekma {4}{W}
//! Enchantment
//!
//! If a source an opponent controls would deal damage to you, prevent 1 of that damage.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Damage a source an opponent controls would deal to you.
static FROM_OPPONENTS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::EachOpponent),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::ProtectionOfTheHekma
    .abilities(&[Ability::replacing(&Replacement::prevents_some_damage(
        &FROM_OPPONENTS,
        1,
    ))])
    .card();
