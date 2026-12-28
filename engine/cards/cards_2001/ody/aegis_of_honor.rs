// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis of Honor {W}
//! Enchantment
//!
//! {1}: The next time an instant or sorcery spell would deal damage to you this turn, that spell
//! deals that damage to its controller instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisOfHonor
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .effect(&redirect_next_spell_to_its_controller())])
    .card();
