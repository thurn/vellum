// Generated from the card store by `just card header`: notes go below the end marker.
//! Bushmaster, Coiled Henchman {1}{G}
//! Legendary Creature — Snake Human Villain, 2/1
//!
//! Deathtouch
//! Each other creature you control with a +1/+1 counter on it has deathtouch.
// End of the generated card header.
// Provisional (unread d880d885c6aa, rulings, ui): `just set debt` says what is left to settle.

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
