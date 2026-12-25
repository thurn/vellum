// Generated from the card store by `just card header`: notes go below the end marker.
//! Corruption of Towashi {4}{U}
//! Enchantment
//!
//! When this enchantment enters, incubate 4. (Create an Incubator token with four +1/+1 counters on
//! it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Whenever a permanent you control transforms or a permanent you control enters transformed, you
//! may draw a card. Do this only once each turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptionOfTowashi
    .abilities(&[
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(4)))),
        Ability::triggered(
            &Trigger::transforms(vellum_card::Subject::A(Filter::Whose(&Players::You))).also(
                &Trigger::enters_transformed(vellum_card::Subject::A(Filter::Whose(&Players::You))),
            ),
        )
        .effect(&may(you(), &draw(you(), 1)))
        .do_only_once_each_turn(),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::INCUBATOR_TOKEN;

    const CORRUPTION: &str = Card::CorruptionOfTowashi;
    const PHYREXIAN_TOKEN: &str = "Phyrexian Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Corruption of Towashi draws when its Incubator transforms")
            .hand(P0, &[CORRUPTION])
            .battlefield(P0, &[Card::Island; 7])
            .actions(&[
                ME.casts(CORRUPTION),
                Resolve,
                Resolve,
                ME.counters(INCUBATOR_TOKEN, CounterKind::PlusOne, 4),
                ME.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 1),
                ME.token_pt(PHYREXIAN_TOKEN, 4, 4),
            ]),
        Scenario::new("Corruption of Towashi draws only once each turn")
            .battlefield(
                P0,
                &[
                    CORRUPTION,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .permanents(
                P0,
                &[
                    Permanent::token(INCUBATOR_TOKEN).counters(CounterKind::PlusOne, 1),
                    Permanent::token(INCUBATOR_TOKEN).counters(CounterKind::PlusOne, 1),
                ],
            )
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                Resolve,
                ME.yes(),
                ME.activates(INCUBATOR_TOKEN, 0),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Hand, 1),
                ME.controls(PHYREXIAN_TOKEN, 2),
            ]),
    ];
}
