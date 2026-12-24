// Generated from the card store by `just card header`: notes go below the end marker.
//! Kambal, Profiteering Mayor {1}{W}{B}
//! Legendary Creature — Human Advisor, 2/4
//!
//! Whenever one or more tokens your opponents control enter, for each of them, create a tapped
//! token that's a copy of it. This ability triggers only once each turn.
//! Whenever one or more tokens you control enter, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::KambalProfiteeringMayor
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[
                    Filter::Token,
                    Filter::Whose(&Players::EachOpponent),
                ])),
            )
            .batched(),
        )
        .effect(&create_copies_arriving(
            you(),
            Objects::Carried,
            Amount::Fixed(1),
            None,
            &Arrival::TAPPED,
        ))
        .triggers_once_each_turn(),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[Filter::Token, yours()])),
            )
            .batched(),
        )
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
