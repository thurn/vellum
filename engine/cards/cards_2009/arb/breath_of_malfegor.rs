// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Malfegor {3}{B}{R}
//! Instant
//!
//! Breath of Malfegor deals 5 damage to each opponent.
// End of the generated card header.
// Phase draft a860875c697c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfMalfegor
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(5),
    })])
    .card();
