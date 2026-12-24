// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Flames {3}{R}
//! Instant
//!
//! Feed the Flames deals 5 damage to target creature. If that creature would die this turn, exile
//! it instead.
// End of the generated card header.
// Provisional (unread abb11bb9c5f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedTheFlames
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
