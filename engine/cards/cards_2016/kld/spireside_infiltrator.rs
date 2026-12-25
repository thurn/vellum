// Generated from the card store by `just card header`: notes go below the end marker.
//! Spireside Infiltrator {2}{R}
//! Creature — Human Rogue, 3/2
//!
//! Whenever this creature becomes tapped, it deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread e8aade2990ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiresideInfiltrator
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
