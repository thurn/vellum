// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Eater {4}{U}{U}
//! Creature — Nightmare Sphinx, 4/3
//!
//! Flash
//! Flying
//! When this creature enters, surveil 4. When you do, you may return target nonland permanent an
//! opponent controls to its owner's hand. (To surveil 4, look at the top four cards of your
//! library, then put any number of them into your graveyard and the rest on top of your library in
//! any order.)
// End of the generated card header.
// Phase draft 9afdc99ad190: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamEater
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&sequence(&[
            surveil(you(), 4),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
