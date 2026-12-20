// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya's Greeting {1}{R}
//! Instant
//!
//! Jaya's Greeting deals 3 damage to target creature. Scry 1.
// End of the generated card header.
// Phase draft df33ccbe5646: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
