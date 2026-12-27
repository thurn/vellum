// Generated from the card store by `just card header`: notes go below the end marker.
//! Paranoid Delusions {U}{B}
//! Sorcery
//!
//! Target player mills three cards.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParanoidDelusions
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[mill(target_player(), 3), cipher()]))])
    .card();
