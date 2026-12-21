// Generated from the card store by `just card header`: notes go below the end marker.
//! Scattershot Archer {G}
//! Creature — Elf Archer, 1/2
//!
//! {T}: This creature deals 1 damage to each creature with flying.
// End of the generated card header.
// Phase draft 94d80a2e695c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
