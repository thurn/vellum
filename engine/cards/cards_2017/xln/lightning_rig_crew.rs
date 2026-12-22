// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning-Rig Crew {2}{R}
//! Creature — Goblin Pirate, 0/5
//!
//! {T}: This creature deals 1 damage to each opponent.
//! Whenever you cast a Pirate spell, untap this creature.
// End of the generated card header.
// Phase draft bbbb51b68ecb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningRigCrew
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Pirate),
        ))
        .effect(&Effect::Untap(this())),
    ])
    .card();
