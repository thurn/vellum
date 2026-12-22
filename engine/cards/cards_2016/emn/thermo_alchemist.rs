// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermo-Alchemist {1}{R}
//! Creature — Human Shaman, 0/3
//!
//! Defender
//! {T}: This creature deals 1 damage to each opponent.
//! Whenever you cast an instant or sorcery spell, untap this creature.
// End of the generated card header.
// Phase draft cf2441bdf4d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThermoAlchemist
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&Effect::Untap(this())),
    ])
    .card();
