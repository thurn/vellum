// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Ants {2}{R}
//! Creature — Insect, 2/1
//!
//! {T}: This creature deals 1 damage to each other creature without flying.
// End of the generated card header.
// Provisional (unread a8a91ebb13f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireAnts
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ])))),
        amount: Amount::Fixed(1),
    })])
    .card();
