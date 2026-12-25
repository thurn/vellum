// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrashing Wumpus {3}{B}{B}
//! Creature — Beast, 3/3
//!
//! {B}: This creature deals 1 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 4a459ac507bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrashingWumpus
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
