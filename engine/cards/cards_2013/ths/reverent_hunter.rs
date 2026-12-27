// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverent Hunter {2}{G}
//! Creature — Human Archer, 1/1
//!
//! When this creature enters, put a number of +1/+1 counters on it equal to your devotion to green.
//! (Each {G} in the mana costs of permanents you control counts toward your devotion to green.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReverentHunter
    .abilities(&[when_enters(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::Devotion {
            players: Players::You,
            colors: Colors::GREEN,
        },
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
