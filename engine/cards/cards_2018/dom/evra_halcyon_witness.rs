// Generated from the card store by `just card header`: notes go below the end marker.
//! Evra, Halcyon Witness {4}{W}{W}
//! Legendary Creature — Avatar, 4/4
//!
//! Lifelink
//! {4}: Exchange your life total with Evra's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvraHalcyonWitness
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::mana(ManaCost::generic(4)))
        .effect(&exchange_life_and_power(you(), this()))])
    .card();
