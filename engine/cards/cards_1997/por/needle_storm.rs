// Generated from the card store by `just card header`: notes go below the end marker.
//! Needle Storm {2}{G}
//! Sorcery
//!
//! Needle Storm deals 4 damage to each creature with flying.
// End of the generated card header.
// Phase draft f87777a3065c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedleStorm
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::Fixed(4),
    })])
    .card();
