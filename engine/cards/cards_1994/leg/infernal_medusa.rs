// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Medusa {3}{B}{B}
//! Creature — Gorgon, 2/4
//!
//! Whenever this creature blocks a creature, destroy that creature at end of combat.
//! Whenever this creature becomes blocked by a non-Wall creature, destroy that creature at end of
//! combat.
// End of the generated card header.
// Provisional (unread 72ca961d1249, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_blocked_by(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Wall)),
        ])
    },
);

pub static CARD: CardDef = Printed::InfernalMedusa
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&delay_with(2, Objects::TriggeredOn)),
        Ability::triggered(&TRIGGER_0).effect(&delay_with(3, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))]),
    ])
    .card();
