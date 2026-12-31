// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, Airbending Master {4}{W}
//! Legendary Creature — Human Avatar Ally, 4/4
//!
//! When Aang enters, airbend another target creature. (Exile it. While it's exiled, its owner may
//! cast it for {2} rather than its mana cost.)
//! Whenever one or more creatures you control leave the battlefield without dying, you get an
//! experience counter.
//! At the beginning of your upkeep, create a 1/1 white Ally creature token for each experience
//! counter you have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
// Token printings as made by: Aang, Airbending Master
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::AangAirbendingMaster
    .abilities(&[
        when_enters(&airbend(target())).target(&TargetSpec::permanent(creature()).other()),
        Ability::triggered(
            &Trigger::of(TriggerEvent::LeavesWithoutDying, Subject::A(creature()))
                .whose(Players::You)
                .batched(),
        )
        .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &ALLY,
                Amount::PlayerCounters(Players::You, CounterKind::Experience),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&ALLY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AANG: &str = Card::AangAirbendingMaster;
    const LESSON: &str = Card::AirbendingLesson;
    const ZUKO: &str = Card::ZukoFirebendingMaster;
    const XP: CounterKind = CounterKind::Experience;

    pub const SCENARIOS: &[Scenario] = &[
        // The counter is the player's. Dying gives no other one.
        Scenario::new("the experience counter stays when Aang, Airbending Master dies")
            .interaction(&[LESSON, Card::Murder])
            .battlefield(
                P0,
                &[
                    AANG,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[LESSON, Card::Murder])
            .library(P0, &[Card::Plains; 2])
            .actions(&[
                ME.casts(LESSON),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.player_counters(XP, 1),
                ME.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Graveyard, AANG, 1),
                stack(0),
                ME.player_counters(XP, 1),
            ]),
        // One counter comes from Zuko's ability and one from Aang's.
        Scenario::new("Aang makes an Ally for each experience counter, whoever gave it")
            .interaction(&[ZUKO, LESSON])
            .battlefield(
                P0,
                &[
                    AANG,
                    ZUKO,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[LESSON])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(LESSON),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.player_counters(XP, 1),
                Resolve,
                Resolve,
                ME.player_counters(XP, 2),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls("Ally Token", 2),
            ]),
        // Aang sees himself leave, and the Aang who returns airbends the other creature.
        Scenario::new("Aang blinked by Cloudshift counts himself and what he airbends")
            .interaction(&[Card::Cloudshift])
            .battlefield(P0, &[AANG, Prop::Vanilla, Card::Plains])
            .hand(P0, &[Card::Cloudshift])
            .actions(&[
                ME.casts(Card::Cloudshift),
                ME.targets(AANG),
                Resolve,
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: AANG,
                        ability: 1,
                    },
                ),
                Resolve,
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.player_counters(XP, 2),
            ]),
        // Three creatures leave at once, so the ability triggers once.
        Scenario::new("Evacuation returning Aang and two creatures gives one experience counter")
            .interaction(&[Card::Evacuation])
            .battlefield(
                P0,
                &[
                    AANG,
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::Evacuation])
            .actions(&[
                ME.casts(Card::Evacuation),
                Resolve,
                stack(1),
                Resolve,
                ME.player_counters(XP, 1),
            ]),
        // A token leaves without dying, and is no card that could be cast again.
        Scenario::new("an airbent token gives an experience counter and ceases to exist")
            .interaction(&[LESSON])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .permanents(P0, &[Permanent::new(AANG), Permanent::token("Ally Token")])
            .hand(P0, &[LESSON])
            .library(P0, &[Card::Plains; 2])
            .actions(&[
                ME.casts(LESSON),
                ME.targets("Ally Token"),
                Resolve,
                Resolve,
                ME.controls("Ally Token", 0),
                ME.has_cards(Zone::Exile, 0),
                ME.player_counters(XP, 1),
            ]),
        // The creature is exiled instead of dying (CR 700.4), so it left without dying.
        Scenario::new("a creature destroyed under Rest in Peace leaves without dying")
            .interaction(&[Card::RestInPeace, Card::Murder])
            .battlefield(
                P0,
                &[
                    AANG,
                    Card::RestInPeace,
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::Murder])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.player_counters(XP, 1),
            ]),
        // The counter goes to the creature's last controller, and the permission to its owner.
        Scenario::new("an airbent borrowed creature is its owner's to cast")
            .interaction(&[LESSON, Card::ActOfTreason])
            .battlefield(
                P0,
                &[
                    AANG,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::ActOfTreason, LESSON])
            .library(P0, &[Card::Plains; 2])
            .battlefield(P1, &[Prop::Flier, Card::Island, Card::Island])
            .library(P1, &[Card::Plains; 2])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(Prop::Flier),
                Resolve,
                ME.casts(LESSON),
                ME.targets(Prop::Flier),
                Resolve,
                Resolve,
                ME.player_counters(XP, 1),
                THEM.has(Zone::Exile, Prop::Flier, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Flier),
                THEM.tapped(Card::Island, 2),
                Resolve,
                THEM.controls(Prop::Flier, 1),
            ]),
    ];
}
