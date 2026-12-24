// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya's Greeting {1}{R}
//! Instant
//!
//! Jaya's Greeting deals 3 damage to target creature. Scry 1.
// End of the generated card header.
// Provisional (unread df33ccbe5646, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JayasGreeting
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            scry(you(), 1),
        ]))])
    .card();
