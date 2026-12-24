// Generated from the card store by `just card header`: notes go below the end marker.
//! Kang, Temporal Tyrant {2}{U}{B}
//! Legendary Creature — Human Villain, 3/4
//!
//! Whenever Kang attacks, he connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
//! Whenever you draw your second card each turn, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft 4f27f496529a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KangTemporalTyrant
    .abilities(&[
        whenever_attacks(&connives(this())),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
