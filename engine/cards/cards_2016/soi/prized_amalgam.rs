// Generated from the card store by `just card header`: notes go below the end marker.
//! Prized Amalgam {1}{U}{B}
//! Creature — Zombie, 3/3
//!
//! Whenever a creature enters, if it entered from your graveyard or you cast it from your
//! graveyard, return this card from your graveyard to the battlefield tapped at the beginning of
//! the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutOnto, Subject, TriggerEvent};

const A_CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::PrizedAmalgam
    .abilities(&[
        Ability::triggered(&A_CREATURE_ENTERS)
            .in_graveyard()
            .only_if(&Condition::EnteredOrCastFromYour(Zone::Graveyard))
            .effect(&delay_with(1, this())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMALGAM: &str = Card::PrizedAmalgam;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Amalgams trigger separately, and each returns tapped at the end step.
        Scenario::new("two Prized Amalgams return tapped after a creature leaves your graveyard")
            .interaction(&[Card::Zombify])
            .hand(P0, &[Card::Zombify])
            .graveyard(P0, &[AMALGAM, AMALGAM, BEARS])
            .battlefield(P0, &[Card::Swamp; 4])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::Zombify),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(AMALGAM, 0),
                advance_to(1, TurnStep::End),
                // The first to return is a creature from your graveyard, so the other
                // triggers again above its own return.
                Resolve,
                Resolve,
                Resolve,
                ME.controls(AMALGAM, 2),
                ME.tapped(AMALGAM, 2),
            ]),
        // The creature entered from the Amalgam owner's graveyard, under an opponent's control.
        Scenario::new("Prized Amalgam returns when an opponent reanimates its owner's creature")
            .interaction(&[Card::Reanimate])
            .hand(P0, &[Card::Reanimate])
            .graveyard(P1, &[AMALGAM, BEARS])
            .battlefield(P0, &[Card::Swamp])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::Reanimate),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.controls(AMALGAM, 1),
                ME.controls(BEARS, 1),
            ]),
        Scenario::new(
            "Prized Amalgam ignores a creature an opponent casts from its owner's graveyard",
        )
        .interaction(&[Card::TinybonesThePickpocket])
        .battlefield(
            P0,
            &[Card::TinybonesThePickpocket, Card::Swamp, Card::Swamp],
        )
        .graveyard(P1, &[AMALGAM, BEARS])
        .library(P0, &[Card::Island])
        .library(P1, &[Card::Island])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Card::TinybonesThePickpocket),
            ME.targets(BEARS),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            stack(0),
            advance_to(1, TurnStep::End),
            stack(0),
            THEM.controls(AMALGAM, 0),
        ]),
        // You cast the creature from your graveyard even if an opponent took control of the spell.
        Scenario::new(
            "Prized Amalgam returns when an opponent takes control of your graveyard-cast creature spell",
        )
        .interaction(&[
            Card::GnawingZombie,
            Card::Gravecrawler,
            Card::PerplexingChimera,
        ])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[Card::GnawingZombie, Card::Swamp])
        .battlefield(P1, &[Card::PerplexingChimera])
        .graveyard(P0, &[AMALGAM, Card::Gravecrawler])
        .library(P0, &[Card::Island])
        .library(P1, &[Card::Island])
        .actions(&[
            ME.casts(Card::Gravecrawler),
            Resolve,
            THEM.yes(),
            Resolve,
            Resolve,
            THEM.controls(Card::Gravecrawler, 1),
            ME.controls(Card::PerplexingChimera, 1),
            ME.controls(AMALGAM, 0),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(AMALGAM, 1),
            ME.tapped(AMALGAM, 1),
        ]),
        // The delayed trigger is about the card as it was in the graveyard.
        Scenario::new("an exiled Prized Amalgam does not return at the end step")
            .interaction(&[Card::TormodsCrypt, Card::Zombify])
            .hand(P0, &[Card::Zombify])
            .graveyard(P0, &[AMALGAM, BEARS])
            .battlefield(
                P0,
                &[
                    Card::TormodsCrypt,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::Zombify),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.activates(Card::TormodsCrypt, 0),
                ME.targets_player(ME),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(AMALGAM, 0),
                ME.has(Zone::Exile, AMALGAM, 1),
            ]),
        Scenario::new("Prized Amalgam returns after Gravecrawler is cast from the graveyard")
            .interaction(&[Card::GnawingZombie, Card::Gravecrawler])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::GnawingZombie, Card::Swamp])
            .graveyard(P0, &[Card::Gravecrawler, Card::PrizedAmalgam])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::Gravecrawler),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::Gravecrawler,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::PrizedAmalgam,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::PrizedAmalgam,
                    count: 1,
                }),
            ]),
        Scenario::new(
            "Prized Amalgam returns after an opponent reanimates a card from its graveyard",
        )
        .interaction(&[Card::MerfolkLooter, Card::NecromanticSummons])
        .seed(0)
        .at(1, P0, TurnStep::Untap)
        .battlefield(P0, &[Card::Swamp; 5])
        .hand(P0, &[Card::NecromanticSummons])
        .library(P0, &[Card::Island; 20])
        .graveyard(P1, &[Card::MerfolkLooter, Card::PrizedAmalgam])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, Card::NecromanticSummons),
            Action::choose(P0, DecisionKind::Target, Card::MerfolkLooter),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::MerfolkLooter,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::PrizedAmalgam,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::PrizedAmalgam),
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: Card::PrizedAmalgam,
                count: 1,
            }),
        ]),
    ];
}
