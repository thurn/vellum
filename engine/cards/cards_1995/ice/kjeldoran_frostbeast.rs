// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Frostbeast {3}{G}{W}
//! Creature — Elemental Beast, 2/4
//!
//! At end of combat, destroy all creatures blocking or blocked by this creature.
// End of the generated card header.
// Provisional (unread 27d984746b2e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranFrostbeast
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)).effect(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Either, &this()),
            ]))),
        ),
    ])
    .card();
