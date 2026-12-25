// Generated from the card store by `just card header`: notes go below the end marker.
//! Yahenni, Undying Partisan {2}{B}
//! Legendary Creature — Aetherborn Vampire, 2/2
//!
//! Haste
//! Whenever a creature an opponent controls dies, put a +1/+1 counter on Yahenni.
//! Sacrifice another creature: Yahenni gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread b7038eec1992, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::YahenniUndyingPartisan
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
