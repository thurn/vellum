// Generated from the card store by `just card header`: notes go below the end marker.
//! Warmonger {3}{R}
//! Creature — Minotaur Monger, 3/3
//!
//! {2}: This creature deals 1 damage to each creature without flying and each player. Any player
//! may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Warmonger
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ])),
            ),
            amount: Amount::Fixed(1),
        })])
    .card();
