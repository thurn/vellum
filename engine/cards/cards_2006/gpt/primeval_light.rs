// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Light {3}{G}
//! Sorcery
//!
//! Destroy all enchantments target player controls.
// End of the generated card header.
// Provisional (unread dc0a0d465334, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimevalLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&destroy(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::ENCHANTMENT),
        )))])
    .card();
