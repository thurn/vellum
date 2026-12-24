// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Erasure {1}{U}
//! Enchantment
//!
//! Whenever you draw a card, you may have target player mill a card.
// End of the generated card header.
// Provisional (unread 519120589ebb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesErasure
    .abilities(
        &[Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::player())
            .effect(&may(you(), &mill(target_player(), 1)))],
    )
    .card();
