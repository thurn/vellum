// Generated from the card store by `just card header`: notes go below the end marker.
//! Incandescent Aria {R}{G}{W}
//! Sorcery
//!
//! Incandescent Aria deals 3 damage to each nontoken creature.
// End of the generated card header.
// Provisional (unread ff3e4d0aad15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncandescentAria
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Token),
        ]))),
        amount: Amount::Fixed(3),
    })])
    .card();
