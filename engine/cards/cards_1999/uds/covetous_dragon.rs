// Generated from the card store by `just card header`: notes go below the end marker.
//! Covetous Dragon {4}{R}
//! Creature — Dragon, 6/5
//!
//! Flying
//! When you control no artifacts, sacrifice this creature.
// End of the generated card header.
// Provisional (unread f5b36d7c7c36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovetousDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            yours(),
        ]))),
        Comparison::Equal,
        Amount::Fixed(0),
    )))
    .effect(&sacrifice(this()))])
    .card();
