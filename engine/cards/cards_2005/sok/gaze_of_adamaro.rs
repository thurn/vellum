// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaze of Adamaro {2}{R}{R}
//! Instant — Arcane
//!
//! Gaze of Adamaro deals damage to target player equal to the number of cards in that player's
//! hand.
// End of the generated card header.
// Provisional (unread fb942643eb04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GazeOfAdamaro
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::player())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Count(&hand_of(&target_player())),
        })])
    .card();
