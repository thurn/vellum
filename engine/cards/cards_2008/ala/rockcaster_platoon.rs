// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockcaster Platoon {5}{W}{W}
//! Creature — Rhino Soldier, 5/7
//!
//! {4}{G}: This creature deals 2 damage to each creature with flying and each player.
// End of the generated card header.
// Provisional (unread edb6fc5f0a9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockcasterPlatoon
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ])),
            ),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
