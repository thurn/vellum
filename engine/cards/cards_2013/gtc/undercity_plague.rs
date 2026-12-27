// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Plague {4}{B}{B}
//! Sorcery
//!
//! Target player loses 1 life, discards a card, then sacrifices a permanent of their choice.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityPlague
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            discard(target_player(), 1),
            sacrifice_chosen(target_player(), Filter::Any, 1),
            cipher(),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Then, Join::Stop])])
    .card();
