// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblins of the Flarg {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
//! When you control a Dwarf, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 092436859181, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinsOfTheFlarg
    .keywords(Keywords::MOUNTAINWALK)
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Dwarf),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))
    .effect(&sacrifice(this()))])
    .card();
