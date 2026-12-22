// Generated from the card store by `just card header`: notes go below the end marker.
//! Squall {2}{G}
//! Sorcery
//!
//! Squall deals 2 damage to each creature with flying.
// End of the generated card header.
// Phase draft 17d30d1f82cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Squall
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
