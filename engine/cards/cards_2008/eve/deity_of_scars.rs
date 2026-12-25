// Generated from the card store by `just card header`: notes go below the end marker.
//! Deity of Scars {B/G}{B/G}{B/G}{B/G}{B/G}
//! Creature — Spirit Avatar, 7/7
//!
//! Trample
//! This creature enters with two -1/-1 counters on it.
//! {B/G}, Remove a -1/-1 counter from this creature: Regenerate this creature.
// End of the generated card header.
// Provisional (unread bc3056010d35, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeityOfScars
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{B/G}"),
            &[CostPart::remove(CounterKind::MinusOne)],
        ))
        .effect(&regenerate(this())),
    ])
    .card();
