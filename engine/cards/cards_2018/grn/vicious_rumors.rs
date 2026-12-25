// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Rumors {B}
//! Sorcery
//!
//! Vicious Rumors deals 1 damage to each opponent. Each opponent discards a card, then mills a
//! card. You gain 1 life.
// End of the generated card header.
// Provisional (unread f0420b0c129e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViciousRumors
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        discard(each_opponent(), 1),
        mill(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then, Join::Stop])])
    .card();
