// Generated from the card store by `just card header`: notes go below the end marker.
//! Needle Storm {2}{G}
//! Sorcery
//!
//! Needle Storm deals 4 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread f87777a3065c, rulings, ui): `just set debt` says what is left to settle.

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
