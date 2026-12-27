// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Slice {4}{B}
//! Sorcery
//!
//! Target opponent loses 3 life.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowSlice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[lose_life(target_player(), 3), cipher()]))])
    .card();
