// Generated from the card store by `just card header`: notes go below the end marker.
//! Squallmonger {3}{G}
//! Creature — Monger, 3/3
//!
//! {2}: This creature deals 1 damage to each creature with flying and each player. Any player may
//! activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Squallmonger
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .effect(&Effect::DealDamage {
            to: Recipients::Both(
                Players::EachPlayer,
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ])),
            ),
            amount: Amount::Fixed(1),
        })])
    .card();
