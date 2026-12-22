// Generated from the card store by `just card header`: notes go below the end marker.
//! Windstorm {X}{G}
//! Instant
//!
//! Windstorm deals X damage to each creature with flying.
// End of the generated card header.
// Phase draft 9dbc1c890eeb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Windstorm
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::X,
    })])
    .card();
