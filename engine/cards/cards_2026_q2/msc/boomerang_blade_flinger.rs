// Generated from the card store by `just card header`: notes go below the end marker.
//! Boomerang, Blade Flinger {1}{B}
//! Legendary Creature — Human Villain, 1/3
//!
//! Whenever Boomerang attacks, he deals 1 damage to each opponent and you gain 1 life.
// End of the generated card header.
// Provisional (unread a6255c9c9e10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoomerangBladeFlinger
    .abilities(&[whenever_attacks(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        gain_life(you(), 1),
    ]))])
    .card();
