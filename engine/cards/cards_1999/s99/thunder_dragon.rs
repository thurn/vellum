// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Dragon {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters, it deals 3 damage to each creature without flying.
// End of the generated card header.
// Provisional (unread 753754a1ea25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderDragon
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(3),
    })])
    .card();
