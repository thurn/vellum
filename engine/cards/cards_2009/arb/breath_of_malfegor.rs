// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Malfegor {3}{B}{R}
//! Instant
//!
//! Breath of Malfegor deals 5 damage to each opponent.
// End of the generated card header.
// Provisional (unread a860875c697c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfMalfegor
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(5),
    })])
    .card();
