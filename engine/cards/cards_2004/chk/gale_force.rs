// Generated from the card store by `just card header`: notes go below the end marker.
//! Gale Force {4}{G}
//! Sorcery
//!
//! Gale Force deals 5 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 96fe28cc7a68, rulings, ui): `just set debt` says what is left to settle.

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
