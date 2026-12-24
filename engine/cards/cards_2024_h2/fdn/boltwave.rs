// Generated from the card store by `just card header`: notes go below the end marker.
//! Boltwave {R}
//! Sorcery
//!
//! Boltwave deals 3 damage to each opponent.
// End of the generated card header.
// Provisional (unread 12d45591bc74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boltwave
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(3),
    })])
    .card();
