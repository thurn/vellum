// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Erasure {1}{U}
//! Enchantment
//!
//! Whenever you draw a card, you may have target player mill a card.
// End of the generated card header.
// Phase draft 519120589ebb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesErasure
    .abilities(
        &[Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::player())
            .effect(&may(you(), &mill(target_player(), 1)))],
    )
    .card();
