// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wretched {3}{B}{B}
//! Creature — Demon, 2/5
//!
//! At end of combat, gain control of all creatures blocking this creature for as long as you
//! control this creature.
// End of the generated card header.
// Provisional (unread 60ec44b3e5c5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWretched
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)).effect(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Blocking, &this()),
                ])),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
