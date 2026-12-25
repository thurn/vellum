// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Soulbreaker {2}{B}
//! Creature — Siren Bard, 1/4
//!
//! Flying
//! Whenever this creature attacks, it deals 1 damage to each opponent and you gain 1 life.
// End of the generated card header.
// Provisional (unread 602c79f8f9e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingSoulbreaker
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        gain_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
