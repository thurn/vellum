// Generated from the card store by `just card header`: notes go below the end marker.
//! Gale Force {4}{G}
//! Sorcery
//!
//! Gale Force deals 5 damage to each creature with flying.
// End of the generated card header.
// Phase draft 96fe28cc7a68: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaleForce
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::Fixed(5),
    })])
    .card();
