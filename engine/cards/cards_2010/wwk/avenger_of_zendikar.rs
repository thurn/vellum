// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenger of Zendikar {5}{G}{G}
//! Creature — Elemental, 5/5
//!
//! When this creature enters, create a 0/1 green Plant creature token for each land you control.
//! Landfall — Whenever a land you control enters, you may put a +1/+1 counter on each Plant
//! creature you control.
// End of the generated card header.
// Provisional (unread 2b9a4dec55dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Avenger of Zendikar
static PLANT: CardDef = Token::PlantToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AvengerOfZendikar
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &PLANT,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
        Ability::triggered(&TRIGGER_1).landfall().effect(&may(
            you(),
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Plant),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        )),
    ])
    .card()
    .creating(&[&PLANT]);
