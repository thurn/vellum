// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Twister {X}{R}{G}
//! Sorcery
//!
//! Savage Twister deals X damage to each creature.
// End of the generated card header.
// Phase draft 628cc023290f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageTwister
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::X,
    })])
    .card();
