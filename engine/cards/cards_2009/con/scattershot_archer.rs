// Generated from the card store by `just card header`: notes go below the end marker.
//! Scattershot Archer {G}
//! Creature — Elf Archer, 1/2
//!
//! {T}: This creature deals 1 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 94d80a2e695c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScattershotArcher
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
