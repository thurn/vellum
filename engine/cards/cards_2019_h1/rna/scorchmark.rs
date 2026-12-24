// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorchmark {1}{R}
//! Instant
//!
//! Scorchmark deals 2 damage to target creature. If that creature would die this turn, exile it
//! instead.
// End of the generated card header.
// Provisional (unread 16e7a769f050, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scorchmark
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
