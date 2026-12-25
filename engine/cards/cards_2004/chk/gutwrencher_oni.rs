// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutwrencher Oni {3}{B}{B}
//! Creature — Demon Spirit, 5/4
//!
//! Trample
//! At the beginning of your upkeep, discard a card if you don't control an Ogre.
// End of the generated card header.
// Provisional (unread ba9f55c1a162, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutwrencherOni
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Ogre),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &discard(you(), 1),
        )),
    ])
    .card();
