// Generated from the card store by `just card header`: notes go below the end marker.
//! Complex Automaton {4}
//! Artifact Creature — Golem, 4/4
//!
//! At the beginning of your upkeep, if you control seven or more permanents, return this creature
//! to its owner's hand.
// End of the generated card header.
// Provisional (unread 16c5085d4b7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ComplexAutomaton
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&return_to_hand(this())),
    ])
    .card();
