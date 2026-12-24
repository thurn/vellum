// Generated from the card store by `just card header`: notes go below the end marker.
//! Aatchik, Emerald Radian {3}{B}{B}{G}
//! Legendary Creature — Insect Druid, 3/3
//!
//! When Aatchik enters, create a 1/1 green Insect creature token for each artifact and/or creature
//! card in your graveyard.
//! Whenever another Insect you control dies, put a +1/+1 counter on Aatchik. Each opponent loses 1
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aatchik, Emerald Radian
static INSECT: CardDef = Token::InsectToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Insect),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AatchikEmeraldRadian
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &INSECT,
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            )),
            Arrival::NONE,
        )),
        Ability::triggered(&TRIGGER_1).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            lose_life(each_opponent(), 1),
        ])),
    ])
    .card()
    .creating(&[&INSECT]);
