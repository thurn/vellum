// Generated from the card store by `just card header`: notes go below the end marker.
//! Painwracker Oni {3}{B}{B}
//! Creature — Demon Spirit, 5/4
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! At the beginning of your upkeep, sacrifice a creature if you don't control an Ogre.
// End of the generated card header.
// Provisional (unread 62fe536ca382, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainwrackerOni
    .keywords(Keywords::FEAR)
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
            &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
        )),
    ])
    .card();
