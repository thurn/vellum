// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Impact {3}{R}
//! Instant
//!
//! Sudden Impact deals damage to target player equal to the number of cards in that player's hand.
// End of the generated card header.
// Provisional (unread 23a256d1667a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenImpact
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::player())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Count(&hand_of(&target_player())),
        })])
    .card();
