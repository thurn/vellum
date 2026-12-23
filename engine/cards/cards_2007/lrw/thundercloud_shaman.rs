// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundercloud Shaman {3}{R}{R}
//! Creature — Giant Shaman, 4/4
//!
//! When this creature enters, it deals damage equal to the number of Giants you control to each
//! non-Giant creature.
// End of the generated card header.
// Phase draft 3624eaf8224b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThundercloudShaman
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Giant)),
        ]))),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Giant),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
