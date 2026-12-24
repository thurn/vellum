// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Fracture {B}
//! Sorcery
//!
//! Target player discards a card.
//! Flashback {3}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 726128b1ba21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullFracture
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{B}"),
        parts: &[],
    }])
    .card();
