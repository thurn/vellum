// Generated from the card store by `just card header`: notes go below the end marker.
//! Mental Vapors {3}{B}
//! Sorcery
//!
//! Target player discards a card.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MentalVapors
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[discard(target_player(), 1), cipher()]))])
    .card();
