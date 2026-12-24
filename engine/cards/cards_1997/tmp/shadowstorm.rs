// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowstorm {R}
//! Sorcery
//!
//! Shadowstorm deals 2 damage to each creature with shadow.
// End of the generated card header.
// Provisional (unread a4a2c95f0028, rulings, ui): `just set debt` says what is left to settle.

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
