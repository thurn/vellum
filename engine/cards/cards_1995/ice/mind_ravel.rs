// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Ravel {2}{B}
//! Sorcery
//!
//! Target player discards a card.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread e292c4117d97, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindRavel
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[discard(target_player(), 1), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
