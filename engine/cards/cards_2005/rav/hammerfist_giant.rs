// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammerfist Giant {4}{R}{R}
//! Creature — Giant Warrior, 5/4
//!
//! {T}: This creature deals 4 damage to each creature without flying and each player.
// End of the generated card header.
// Provisional (unread 9f1cefabaf1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerfistGiant
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
        ),
        amount: Amount::Fixed(4),
    })])
    .card();
