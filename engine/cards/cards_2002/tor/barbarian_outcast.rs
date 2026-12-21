// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbarian Outcast {1}{R}
//! Creature — Human Barbarian Beast, 2/2
//!
//! When you control no Swamps, sacrifice this creature.
// End of the generated card header.
// Phase draft cf18dde14be8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbarianOutcast
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            yours(),
        ]))),
        Comparison::Equal,
        Amount::Fixed(0),
    )))
    .effect(&sacrifice(this()))])
    .card();
