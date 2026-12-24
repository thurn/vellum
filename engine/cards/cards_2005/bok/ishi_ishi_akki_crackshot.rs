// Generated from the card store by `just card header`: notes go below the end marker.
//! Ishi-Ishi, Akki Crackshot {1}{R}
//! Legendary Creature — Goblin Warrior, 1/1
//!
//! Whenever an opponent casts a Spirit or Arcane spell, Ishi-Ishi deals 2 damage to that player.
// End of the generated card header.
// Provisional (unread dd07aa3c8d2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IshiIshiAkkiCrackshot
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&deal_damage_to(that_player(), 2))])
    .card();
