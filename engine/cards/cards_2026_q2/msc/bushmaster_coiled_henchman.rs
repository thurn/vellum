// Generated from the card store by `just card header`: notes go below the end marker.
//! Bushmaster, Coiled Henchman {1}{G}
//! Legendary Creature — Snake Human Villain, 2/1
//!
//! Deathtouch
//! Each other creature you control with a +1/+1 counter on it has deathtouch.
// End of the generated card header.
// Phase draft d880d885c6aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BushmasterCoiledHenchman
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
