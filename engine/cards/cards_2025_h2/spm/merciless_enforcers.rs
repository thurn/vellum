// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Enforcers {1}{B}
//! Creature — Human Mercenary Villain, 2/1
//!
//! Lifelink
//! {3}{B}: This creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread ff0b252c8eec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessEnforcers
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
