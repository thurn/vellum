// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowstorm {R}
//! Sorcery
//!
//! Shadowstorm deals 2 damage to each creature with shadow.
// End of the generated card header.
// Phase draft a4a2c95f0028: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shadowstorm
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::SHADOW),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
