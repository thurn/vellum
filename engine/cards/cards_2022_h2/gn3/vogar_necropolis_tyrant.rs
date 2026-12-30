// Generated from the card store by `just card header`: notes go below the end marker.
//! Vogar, Necropolis Tyrant {3}{B}{B}
//! Legendary Creature — Zombie Giant, 4/4
//!
//! Menace
//! Whenever another creature dies during your turn, put a +1/+1 counter on Vogar.
//! When Vogar dies, draw a card for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VogarNecropolisTyrant
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .triggers_while(&Condition::TurnOf(Players::You))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::PlusOne),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VOGAR: &str = Card::VogarNecropolisTyrant;

    pub const SCENARIOS: &[Scenario] = &[
        // The counters are those Vogar had as it last was on the battlefield.
        Scenario::new("Vogar's controller draws a card for each counter it died with")
            .permanents(
                P0,
                &[Permanent::new(VOGAR).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::Murder])
            .library(P0, &[Card::Swamp; 4])
            .interaction(&[Card::Murder])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(VOGAR),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 0),
            ]),
    ];
}
