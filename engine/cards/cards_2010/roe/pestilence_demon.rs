// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilence Demon {5}{B}{B}{B}
//! Creature — Demon, 7/6
//!
//! Flying
//! {B}: This creature deals 1 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 8253d8733ed6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilenceDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
