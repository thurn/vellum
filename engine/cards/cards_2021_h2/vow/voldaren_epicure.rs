// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Epicure {R}
//! Creature — Vampire, 1/1
//!
//! When this creature enters, it deals 1 damage to each opponent. Create a Blood token. (It's an
//! artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 25e2869ea23a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::VoldarenEpicure
    .abilities(&[when_enters(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        create_tokens(you(), &BLOOD, 1),
    ]))])
    .card()
    .creating(&[&BLOOD]);
