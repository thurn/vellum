// Generated from the card store by `just card header`: notes go below the end marker.
//! Overabundance {1}{R}{G}
//! Enchantment
//!
//! Whenever a player taps a land for mana, that player adds one mana of any type that land
//! produced, and this enchantment deals 1 damage to the player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overabundance
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::A(Filter::Types(Types::LAND)),
        Added::TypeProduced,
    ))
    .effect(&deal_damage_to(that_player(), 1))])
    .card();
