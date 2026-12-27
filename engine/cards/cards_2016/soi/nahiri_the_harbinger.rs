// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri, the Harbinger {2}{R}{W}
//! Legendary Planeswalker — Nahiri, loyalty 4
//!
//! +2: You may discard a card. If you do, draw a card.
//! −2: Exile target enchantment, tapped artifact, or tapped creature.
//! −8: Search your library for an artifact or creature card, put it onto the battlefield, then
//! shuffle. It gains haste. Return it to your hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NahiriTheHarbinger
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Tapped]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                ]),
            ))
            .effect(&exile(target())),
        Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
            search(
                you(),
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                Found::OntoBattlefield,
            ),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(3, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NAHIRI: &str = Card::NahiriTheHarbinger;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nahiri fetches a hasty creature and returns it at the next end step")
            .permanents(
                P0,
                &[Permanent::new(NAHIRI).counters(CounterKind::Loyalty, 9)],
            )
            .library(P0, &[BEARS, Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(NAHIRI, 2),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.controls(BEARS, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(BEARS, 0),
                ME.has(Zone::Hand, BEARS, 1),
            ]),
        Scenario::new("a creature Nahiri fetched that was blinked stays on the battlefield")
            .interaction(&[Card::Cloudshift])
            .permanents(
                P0,
                &[
                    Permanent::new(NAHIRI).counters(CounterKind::Loyalty, 9),
                    Permanent::new(Card::Plains),
                ],
            )
            .hand(P0, &[Card::Cloudshift])
            .library(P0, &[BEARS, Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(NAHIRI, 2),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.casts(Card::Cloudshift),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Hand, BEARS, 0),
            ]),
        Scenario::new("Nahiri does not return a creature that Grafdigger's Cage kept in the library")
            .interaction(&[Card::GrafdiggersCage])
            .permanents(
                P0,
                &[Permanent::new(NAHIRI).counters(CounterKind::Loyalty, 9)],
            )
            .battlefield(P1, &[Card::GrafdiggersCage])
            .library(P0, &[BEARS, Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(NAHIRI, 2),
                Resolve,
                ME.picks_up_to(BEARS),
                advance_to(1, TurnStep::End),
                stack(0),
                ME.has(Zone::Library, BEARS, 1),
                ME.has(Zone::Hand, BEARS, 0),
            ]),
    ];
}
