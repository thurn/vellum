// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiraling Embers {3}{R}
//! Sorcery — Arcane
//!
//! Spiraling Embers deals damage to any target equal to the number of cards in your hand.
// End of the generated card header.
// Provisional (unread f229fcb72937, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpiralingEmbers
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&hand_of(&Players::You)),
        })])
    .card();
