// Generated from the card store by `just card header`: notes go below the end marker.
//! Marrow Shards {W/P}
//! Instant
//!
//! ({W/P} can be paid with either {W} or 2 life.)
//! Marrow Shards deals 1 damage to each attacking creature.
// End of the generated card header.
// Provisional (unread 9de11cac4503, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarrowShards
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
