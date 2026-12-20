// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyroclasm {1}{R}
//! Sorcery
//!
//! Pyroclasm deals 2 damage to each creature.
// End of the generated card header.

use crate::prelude::*;

/// Implemented so generated scenarios deal damage to each creature after a card prevents damage
/// to one, showing which permanent its shield covers and how much it prevents.
pub static CARD: CardDef = Printed::Pyroclasm
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(2),
    })])
    .card();
