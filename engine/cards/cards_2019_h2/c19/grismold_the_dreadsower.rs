// Generated from the card store by `just card header`: notes go below the end marker.
//! Grismold, the Dreadsower {1}{B}{G}
//! Legendary Creature — Troll Shaman, 3/3
//!
//! Trample
//! At the beginning of your end step, each player creates a 1/1 green Plant creature token.
//! Whenever a creature token dies, put a +1/+1 counter on Grismold.
// End of the generated card header.
// Provisional (unread 818f4383c67e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grismold, the Dreadsower
static PLANT: CardDef = Token::PlantToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::GrismoldTheDreadsower
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            each_player(),
            &PLANT,
            1,
        )),
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&PLANT]);
