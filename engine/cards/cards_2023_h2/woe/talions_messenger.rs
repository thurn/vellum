// Generated from the card store by `just card header`: notes go below the end marker.
//! Talion's Messenger {2}{U}
//! Creature — Faerie Noble, 1/3
//!
//! Flying
//! Whenever you attack with one or more Faeries, draw a card, then discard a card. When you discard
//! a card this way, put a +1/+1 counter on target Faerie you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalionsMessenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Faerie),
            Declared::at_least(1),
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Faerie),
                yours(),
            ])))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
