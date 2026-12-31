// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis, Captive Kingpin {2}{B}{R}
//! Legendary Creature — Demon, 4/3
//!
//! Flying, trample
//! Whenever one or more opponents each lose exactly 1 life, put a +1/+1 counter on Ob Nixilis.
//! Exile the top card of your library. Until your next end step, you may play that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObNixilisCaptiveKingpin
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::opponents_lose_exact_life(1)).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OB: &str = Card::ObNixilisCaptiveKingpin;
    const TREMORS: &str = Card::ImpactTremors;
    const CELEBRANT: &str = Card::ZulaportCutthroat;

    pub const SCENARIOS: &[Scenario] = &[
        // 2023-05-12: "Ob Nixilis's last ability will trigger if an opponent is dealt exactly 1
        // damage", and the card it exiles is played at its normal time and cost.
        Scenario::new("exactly 1 damage to an opponent puts a counter and exiles a playable card")
            .interaction(&[TREMORS])
            .battlefield(P0, &[OB, TREMORS, Card::Forest, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .library(P0, &[Card::Swamp, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                Resolve,
                THEM.life(19),
                stack(1),
                Resolve,
                ME.pt(OB, 5, 4),
                ME.has(Zone::Exile, Card::Swamp, 1),
                ME.plays(Card::Swamp),
                ME.controls(Card::Swamp, 1),
            ]),
        // 2023-05-12: "if three 1/1 creatures deal combat damage to an opponent, that player loses
        // 3 life. Ob Nixilis's ability won't trigger."
        Scenario::new("combat damage from several creatures is one loss of more than 1 life")
            .interaction(&[CELEBRANT])
            .battlefield(P0, &[OB, CELEBRANT, CELEBRANT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CELEBRANT),
                ME.attacks_with(CELEBRANT),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.pt(OB, 4, 3),
            ]),
        Scenario::new("combat damage of exactly 1 triggers it")
            .interaction(&[CELEBRANT])
            .battlefield(P0, &[OB, CELEBRANT])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CELEBRANT),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
                ME.pt(OB, 5, 4),
                ME.has(Zone::Exile, Card::Island, 1),
            ]),
        Scenario::new("one instruction that costs two opponents 1 life each triggers it once")
            .interaction(&[TREMORS])
            .seats(3)
            .battlefield(P0, &[OB, TREMORS, Card::Forest, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .library(P0, &[Card::Swamp, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                Resolve,
                THEM.life(19),
                Player(P2).life(19),
                stack(1),
                Resolve,
                ME.pt(OB, 5, 4),
            ]),
        Scenario::new("Orzhov Guildmage draining each player for 1 triggers Ob Nixilis")
            .interaction(&[Card::OrzhovGuildmage])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &[
                    "Ob Nixilis, Captive Kingpin",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Orzhov Guildmage",
                ],
            )
            .library(P0, &["Island"; 20])
            .command_zone(P0, &["Isamaru, Hound of Konda"])
            .life(P1, 20)
            .library(P1, &["Island"; 20])
            .command_zone(P1, &["Isamaru, Hound of Konda"])
            .life(P2, 20)
            .library(P2, &["Island"; 20])
            .command_zone(P2, &["Isamaru, Hound of Konda"])
            .life(P3, 20)
            .library(P3, &["Island"; 20])
            .command_zone(P3, &["Isamaru, Hound of Konda"])
            .actions(&[
                Action::activate(P0, "Orzhov Guildmage", 1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Ob Nixilis, Captive Kingpin",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("Crushing Disappointment's 2 life lost does not trigger Ob Nixilis")
            .interaction(&[Card::CrushingDisappointment])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &[
                    "Ob Nixilis, Captive Kingpin",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                ],
            )
            .hand(P0, &["Crushing Disappointment"])
            .library(P0, &["Island"; 20])
            .command_zone(P0, &["Isamaru, Hound of Konda"])
            .life(P1, 20)
            .library(P1, &["Island"; 20])
            .command_zone(P1, &["Isamaru, Hound of Konda"])
            .life(P2, 20)
            .library(P2, &["Island"; 20])
            .command_zone(P2, &["Isamaru, Hound of Konda"])
            .life(P3, 20)
            .library(P3, &["Island"; 20])
            .command_zone(P3, &["Isamaru, Hound of Konda"])
            .actions(&[
                Action::cast(P0, "Crushing Disappointment"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Ob Nixilis, Captive Kingpin",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
        Scenario::new("an opponent paying 2 life for Book of Rass does not trigger Ob Nixilis")
            .interaction(&[Card::BookOfRass])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(P0, &["Ob Nixilis, Captive Kingpin"])
            .library(P0, &["Island"; 20])
            .command_zone(P0, &["Isamaru, Hound of Konda"])
            .life(P1, 20)
            .library(P1, &["Island"; 20])
            .command_zone(P1, &["Isamaru, Hound of Konda"])
            .life(P2, 20)
            .library(P2, &["Island"; 20])
            .command_zone(P2, &["Isamaru, Hound of Konda"])
            .life(P3, 20)
            .battlefield(P3, &["Forest", "Forest", "Book of Rass"])
            .library(P3, &["Island"; 20])
            .command_zone(P3, &["Isamaru, Hound of Konda"])
            .actions(&[
                Action::activate(P3, "Book of Rass", 0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Ob Nixilis, Captive Kingpin",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
        Scenario::new("1 life lost to Acolyte of Xathrid triggers Ob Nixilis")
            .interaction(&[Card::AcolyteOfXathrid])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &[
                    "Ob Nixilis, Captive Kingpin",
                    "Swamp",
                    "Swamp",
                    "Acolyte of Xathrid",
                ],
            )
            .library(P0, &["Island"; 20])
            .command_zone(P0, &["Isamaru, Hound of Konda"])
            .life(P1, 20)
            .library(P1, &["Island"; 20])
            .command_zone(P1, &["Isamaru, Hound of Konda"])
            .life(P2, 20)
            .library(P2, &["Island"; 20])
            .command_zone(P2, &["Isamaru, Hound of Konda"])
            .life(P3, 20)
            .library(P3, &["Island"; 20])
            .command_zone(P3, &["Isamaru, Hound of Konda"])
            .actions(&[
                Action::activate(P0, "Acolyte of Xathrid", 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P2 }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Ob Nixilis, Captive Kingpin",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("Blood Pact making an opponent lose 2 life does not trigger Ob Nixilis")
            .interaction(&[Card::BloodPact])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &["Ob Nixilis, Captive Kingpin", "Swamp", "Swamp", "Swamp"],
            )
            .hand(P0, &["Blood Pact"])
            .library(P0, &["Island"; 20])
            .command_zone(P0, &["Isamaru, Hound of Konda"])
            .life(P1, 20)
            .library(P1, &["Island"; 20])
            .command_zone(P1, &["Isamaru, Hound of Konda"])
            .life(P2, 20)
            .library(P2, &["Island"; 20])
            .command_zone(P2, &["Isamaru, Hound of Konda"])
            .life(P3, 20)
            .library(P3, &["Island"; 20])
            .command_zone(P3, &["Isamaru, Hound of Konda"])
            .actions(&[
                Action::cast(P0, "Blood Pact"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Ob Nixilis, Captive Kingpin",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];
}
