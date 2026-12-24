// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault Intercessor {1}{W}{B}
//! Creature — Astartes Warrior, 3/2
//!
//! First strike, menace
//! Chainsword — Whenever a creature an opponent controls dies, that player loses 2 life.
// End of the generated card header.
// Provisional (unread 3f75c96b514f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::AssaultIntercessor
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&lose_life(Players::ControllerOf(that_card()), 2))
    ])
    .flavor_words(&[FlavorWord::new(0, "Chainsword")])
    .card();
