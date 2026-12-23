// Generated from the card store by `just card header`: notes go below the end marker.
//! Arena Rector {3}{W}
//! Creature — Human Cleric, 1/2
//!
//! When this creature dies, you may exile it. If you do, search your library for a planeswalker
//! card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Phase draft 9baa8a381a63: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArenaRector
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
        if_then(
            Condition::Did,
            &search(
                you(),
                Filter::Types(Types::PLANESWALKER),
                Found::OntoBattlefield,
            ),
        ),
    ]))])
    .card();
