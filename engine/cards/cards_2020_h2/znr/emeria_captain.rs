// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeria Captain {3}{W}
//! Creature — Angel Warrior, 1/1
//!
//! Flying, vigilance
//! When this creature enters, put a +1/+1 counter on it for each creature in your party. (Your
//! party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmeriaCaptain
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::Party(Players::You),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
