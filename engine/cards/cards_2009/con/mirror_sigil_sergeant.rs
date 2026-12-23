// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror-Sigil Sergeant {5}{W}
//! Creature — Rhino Soldier, 4/4
//!
//! Trample
//! At the beginning of your upkeep, if you control a blue permanent, you may create a token that's
//! a copy of this creature.
// End of the generated card header.
// Phase draft 8daa43acbf37: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorSigilSergeant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Colors(Colors::BLUE),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may(you(), &create_copy(you(), this()))),
    ])
    .card();
