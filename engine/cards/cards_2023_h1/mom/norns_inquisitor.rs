// Generated from the card store by `just card header`: notes go below the end marker.
//! Norn's Inquisitor {1}{W}
//! Creature — Phyrexian Knight, 1/1
//!
//! When this creature enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it
//! and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Whenever a permanent you control transforms into a Phyrexian, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NornsInquisitor
    .abilities(&[
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2)))),
        Ability::triggered(&Trigger::transforms(vellum_card::Subject::A(Filter::All(
            &[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ],
        ))))
        .effect(&add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::INCUBATOR_TOKEN;

    const INQUISITOR: &str = Card::NornsInquisitor;
    const PHYREXIAN_TOKEN: &str = "Phyrexian Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Norn's Inquisitor adds a counter to its transformed Incubator")
            .hand(P0, &[INQUISITOR])
            .battlefield(P0, &[Card::Plains; 4])
            .actions(&[
                ME.casts(INQUISITOR),
                Resolve,
                Resolve,
                ME.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                Resolve,
                ME.counters(PHYREXIAN_TOKEN, CounterKind::PlusOne, 3),
                ME.token_pt(PHYREXIAN_TOKEN, 3, 3),
            ]),
        Scenario::new("Norn's Inquisitor ignores an opponent's Incubator")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[INQUISITOR])
            .battlefield(P1, &[Card::Island, Card::Island])
            .permanents(
                P1,
                &[Permanent::token(INCUBATOR_TOKEN).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                THEM.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                stack(0),
                THEM.counters(PHYREXIAN_TOKEN, CounterKind::PlusOne, 1),
            ]),
    ];
}
