// Generated from the card store by `just card header`: notes go below the end marker.
//! Anafenza, the Foremost {W}{B}{G}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Whenever Anafenza attacks, put a +1/+1 counter on another target tapped creature you control.
//! If a nontoken creature an opponent owns would die or a creature card not on the battlefield
//! would be put into an opponent's graveyard, exile that card instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnafenzaTheForemost
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Tapped,
                    ]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::replacing(&Replacement::put_into(
            &Filter::All(&[
                creature(),
                Filter::Not(&Filter::Token),
                Filter::Owned(&Players::EachOpponent),
            ]),
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Anafenza exiles Butcher Ghoul killed by Lightning Bolt, so it does not undie",
        )
        .interaction(&[Card::ButcherGhoul, Card::LightningBolt])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Swamp, Card::Swamp])
        .hand(P0, &[Card::ButcherGhoul])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::Mountain, Card::AnafenzaTheForemost])
        .hand(P1, &[Card::LightningBolt])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::ButcherGhoul),
            Action::pass(P1),
            Action::cast(P1, Card::LightningBolt),
            Action::choose(P1, DecisionKind::Target, Card::ButcherGhoul),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::AnafenzaTheForemost,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::LightningBolt),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::ButcherGhoul,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::ButcherGhoul),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(Card::ButcherGhoul),
                count: 0,
            }),
        ]),
        Scenario::new(
            "Anafenza destroyed by Wrath of God still exiles Butcher Ghoul dying with her",
        )
        .interaction(&[Card::ButcherGhoul, Card::WrathOfGod])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Swamp, Card::Swamp])
        .hand(P0, &[Card::ButcherGhoul])
        .library(P0, &[Card::Island; 20])
        .battlefield(
            P1,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::AnafenzaTheForemost,
            ],
        )
        .hand(P1, &[Card::WrathOfGod])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::ButcherGhoul),
            Action::cast(P1, Card::WrathOfGod),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::AnafenzaTheForemost),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::WrathOfGod),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::ButcherGhoul,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::ButcherGhoul),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(Card::ButcherGhoul),
                count: 0,
            }),
        ]),
        Scenario::new("Anafenza puts a +1/+1 counter on another tapped creature when she attacks")
            .permanents(
                P0,
                &[
                    Permanent::new(Card::AnafenzaTheForemost),
                    Permanent::new(Prop::Vanilla).tapped(),
                ],
            )
            .actions(&[
                ME.attacks_with(Card::AnafenzaTheForemost),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(Card::AnafenzaTheForemost, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Anafenza exiles an opponent's nontoken creature that dies")
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::AnafenzaTheForemost,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::Murder])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 0),
            ]),
        Scenario::new("Anafenza exiles a creature that dies in combat with it")
            .interaction(&[Card::SkyrakerGiant])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::AnafenzaTheForemost])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::SkyrakerGiant])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, Card::SkyrakerGiant),
                Action::choose(P0, DecisionKind::Blocker, Card::AnafenzaTheForemost),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::SkyrakerGiant),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::SkyrakerGiant),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AnafenzaTheForemost,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::AnafenzaTheForemost),
                    count: 1,
                }),
            ]),
        Scenario::new(
            "Anafenza exiles an opponent's animated Chimeric Idol instead of letting it die",
        )
        .interaction(&[Card::ChimericIdol])
        .at(1, P0, TurnStep::PrecombatMain)
        .format(GameFormat::Commander)
        .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Forest])
        .library(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .command_zone(P0, &[Card::AnafenzaTheForemost])
        .battlefield(
            P1,
            &[
                Card::ChimericIdol,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .library(
            P1,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .command_zone(P1, &[Prop::Vanilla])
        .actions(&[
            Action::cast(P0, Card::AnafenzaTheForemost),
            Action::Resolve,
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P1, Card::ChimericIdol, 0),
            Action::Resolve,
            Action::pass(P1),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::Attacker, Card::ChimericIdol),
            Action::pass(P1),
            Action::choose(P0, DecisionKind::Blocker, Card::AnafenzaTheForemost),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 40,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 40,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::ChimericIdol),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(Card::ChimericIdol),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::ChimericIdol),
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::ChimericIdol,
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: Card::Mountain,
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: Card::Mountain,
                count: 3,
            }),
        ]),
    ];
}
