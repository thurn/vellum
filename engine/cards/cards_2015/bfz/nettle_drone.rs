// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettle Drone {2}{R}
//! Creature — Eldrazi Drone, 3/1
//!
//! Devoid (This card has no color.)
//! {T}: This creature deals 1 damage to each opponent.
//! Whenever you cast a colorless spell, untap this creature.
// End of the generated card header.
// Phase draft a51393936f8d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NettleDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless))
            .effect(&Effect::Untap(this())),
    ])
    .card();
