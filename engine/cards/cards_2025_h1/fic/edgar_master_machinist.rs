// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar, Master Machinist {2}{R}{W}
//! Legendary Creature — Human Artificer Noble, 2/4
//!
//! Once during each of your turns, you may cast an artifact spell from your graveyard. If you cast
//! a spell this way, that artifact enters tapped.
//! Tools — Whenever Edgar attacks, it gets +X/+0 until end of turn, where X is the greatest mana
//! value among artifacts you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdgarMasterMachinist
    .abilities(&[
        Ability::cast_from_graveyard_each_turn_tapped(&Filter::Types(Types::ARTIFACT)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Greatest(
                        Stat::ManaValue,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(1, "Tools")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EDGAR: &str = Card::EdgarMasterMachinist;
    /// An artifact creature for {0}, and a creature that is no artifact.
    const ROBOT: &str = Prop::ColorlessCreature;
    const PLAIN: &str = Prop::Vanilla;
    /// A spell in hand, so that its controller always has something to decide.
    const OTHER: &str = Prop::FlashCreature;

    const BASE: Scenario = Scenario::setup()
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Edgar's Golgari Signet cast from the graveyard enters tapped")
            .interaction(&[Card::LightningBolt, Card::GolgariSignet])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::EdgarMasterMachinist,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::LightningBolt])
            .graveyard(P0, &[Card::GolgariSignet])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::GolgariSignet),
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GolgariSignet,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Mountain,
                    count: 3,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Mountain,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::GolgariSignet,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::GolgariSignet,
                    count: 0,
                }),
            ]),
        Scenario::new("Edgar allows one artifact from your graveyard each turn, on your turn only")
            .interaction(&[Card::GolgariSignet, Card::OrzhovSignet, Card::BearTrap])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::EdgarMasterMachinist,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .graveyard(P0, &[Card::GolgariSignet, Card::BearTrap])
            .library(P0, &[Card::Island; 20])
            .graveyard(P1, &[Card::OrzhovSignet])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::OrzhovSignet,
                    available: false,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::GolgariSignet,
                    available: true,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::BearTrap,
                    available: true,
                }),
                Action::cast(P0, Card::GolgariSignet),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::BearTrap,
                    available: false,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Card::OrzhovSignet,
                    available: false,
                }),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P0, Card::BearTrap),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GolgariSignet,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::BearTrap,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::BearTrap,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::BearTrap,
                    count: 0,
                }),
            ]),
        Scenario::new(
            "a Golgari Signet Edgar cast and Remand returned is cast again from hand untapped",
        )
        .interaction(&[Card::GolgariSignet, Card::EliteVanguard, Card::Remand])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::EdgarMasterMachinist,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .graveyard(P0, &[Card::GolgariSignet, Card::EliteVanguard])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::Island, Card::Island])
        .hand(P1, &[Card::Remand])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::GolgariSignet),
            Action::cast(P1, Card::Remand),
            Action::cast(P0, Card::GolgariSignet),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::GolgariSignet,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::Remand),
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: Card::Plains,
                count: 4,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: Card::Plains,
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: Card::GolgariSignet,
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: Card::GolgariSignet,
                count: 0,
            }),
        ]),
        Scenario::new("Edgar casts Horn of Valhalla from the graveyard as the artifact")
            .interaction(&[Card::HornOfValhalla])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::EdgarMasterMachinist,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .graveyard(P0, &[Card::HornOfValhalla])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::HornOfValhalla,
                    available: true,
                }),
                Action::cast(P0, Card::HornOfValhalla),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::HornOfValhalla,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Plains,
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Plains,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::HornOfValhalla,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::HornOfValhalla,
                    count: 0,
                }),
            ]),
        BASE.titled("an artifact cast from the graveyard enters tapped, once a turn")
            .battlefield(P0, &[EDGAR])
            .hand(P0, &[OTHER])
            .graveyard(P0, &[ROBOT, ROBOT])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                ME.controls(ROBOT, 1),
                ME.tapped(ROBOT, 1),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: ROBOT,
                    available: false,
                }),
            ]),
        BASE.titled("an artifact cast from the hand enters untapped")
            .battlefield(P0, &[EDGAR])
            .hand(P0, &[ROBOT, OTHER])
            .actions(&[ME.casts(ROBOT), Resolve, ME.tapped(ROBOT, 0)]),
        BASE.titled("a creature that is no artifact stays in the graveyard")
            .battlefield(P0, &[EDGAR, Card::Island, Card::Island, Card::Swamp])
            .hand(P0, &[OTHER])
            .graveyard(P0, &[PLAIN])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Graveyard,
                card: PLAIN,
                available: false,
            })]),
    ];
}
