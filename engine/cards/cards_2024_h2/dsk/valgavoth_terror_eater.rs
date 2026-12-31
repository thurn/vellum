// Generated from the card store by `just card header`: notes go below the end marker.
//! Valgavoth, Terror Eater {6}{B}{B}{B}
//! Legendary Creature — Elder Demon, 9/9
//!
//! Flying, lifelink
//! Ward—Sacrifice three nonland permanents.
//! If a card you didn't control would be put into an opponent's graveyard from anywhere, exile it
//! instead.
//! During your turn, you may play cards exiled with Valgavoth. If you cast a spell this way, pay
//! life equal to its mana value rather than pay its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A card an opponent owns, so that it would go to that player's graveyard, that you didn't
/// control where it is. A card in a hand or a library, which nobody controls, is one.
static NOT_YOURS: Filter = Filter::All(&[
    Filter::Owned(&Players::EachOpponent),
    Filter::Not(&Filter::Token),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

static PLAY_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastExiledWithThis {
        flash: false,
        any_mana: false,
        lands: true,
        pay_life: true,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ValgavothTerrorEater
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Not(&Filter::Types(Types::LAND)),
            3,
        )])),
        Ability::replacing(&Replacement::put_into(
            &NOT_YOURS,
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::rule_change(&PLAY_EXILED).only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Valgavoth exiles by controller after Legerdemain trades creatures")
            .interaction(&[
                Card::VolcanicIsland,
                Card::EliteVanguard,
                Card::GoblinPiker,
                Card::Legerdemain,
                Card::Pyroclasm,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::GoblinPiker,
                ],
            )
            .hand(P0, &[Card::Pyroclasm, Card::Legerdemain])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::ValgavothTerrorEater, Card::EliteVanguard])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Legerdemain),
                Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
                Action::choose(P0, DecisionKind::Target, Card::GoblinPiker),
                Action::cast(P0, Card::Pyroclasm),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: None,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 1,
                }),
            ]),
        Scenario::new(
            "Cards Valgavoth's ward exiled stop being castable when Cloudshift blinks it",
        )
        .interaction(&[
            Card::LightningBolt,
            Card::EliteVanguard,
            Card::GoblinPiker,
            Card::Cloudshift,
        ])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::ValgavothTerrorEater, Card::Plains])
        .hand(P0, &[Card::Cloudshift])
        .library(P0, &[Card::Island; 20])
        .battlefield(
            P1,
            &[
                Card::GrizzlyBears,
                Card::EliteVanguard,
                Card::GoblinPiker,
                Card::Mountain,
            ],
        )
        .hand(P1, &[Card::LightningBolt])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::pass(P0),
            Action::cast(P1, Card::LightningBolt),
            Action::choose(P1, DecisionKind::Target, Card::ValgavothTerrorEater),
            Action::pass(P0),
            Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
            Action::choose(P1, DecisionKind::ChooseObject, Card::GrizzlyBears),
            Action::choose(P1, DecisionKind::ChooseObject, Card::EliteVanguard),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::GrizzlyBears,
                available: true,
            }),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::EliteVanguard,
                available: true,
            }),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::GoblinPiker,
                available: true,
            }),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::LightningBolt,
                available: true,
            }),
            Action::cast(P0, Card::Cloudshift),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::GrizzlyBears,
                available: false,
            }),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::EliteVanguard,
                available: false,
            }),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::GoblinPiker,
                available: false,
            }),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: Card::LightningBolt,
                available: false,
            }),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: None,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: None,
                count: 4,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: None,
                count: 1,
            }),
        ]),
        Scenario::new("Valgavoth exiles the cards an opponent mills with Tome Scour")
            .interaction(&[Card::TomeScour])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::ValgavothTerrorEater, Card::Island])
            .hand(P0, &[Card::TomeScour])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::TomeScour),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: None,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: None,
                    count: 5,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 1,
                }),
            ]),
    ];
}
