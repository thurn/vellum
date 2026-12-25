// Generated from the card store by `just card header`: notes go below the end marker.
//! White Widow, Yelena Belova {1}{B}
//! Legendary Creature — Human Assassin Villain, 1/2
//!
//! Deathtouch
//! Whenever a creature you control with deathtouch deals combat damage to a player, put a +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (unread 9605a1289580, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::WhiteWidowYelenaBelova
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::DEATHTOUCH),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&add_counters(that_card(), CounterKind::PlusOne, 1))])
    .card();
