// Generated from the card store by `just card header`: notes go below the end marker.
//! Gix, Yawgmoth Praetor {1}{B}{B}
//! Legendary Creature — Phyrexian Praetor, 3/3
//!
//! Whenever a creature deals combat damage to one of your opponents, its controller may pay 1 life.
//! If they do, they draw a card.
//! {4}{B}{B}{B}, Discard X cards: Exile the top X cards of target opponent's library. You may play
//! lands and cast spells from among cards exiled this way without paying their mana costs.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const ITS_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::GixYawgmothPraetor
    .abilities(&[
        Ability::triggered(
            &Trigger::deals_damage(Subject::A(creature()), Dealing::Combat, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .effect(&sequence(&[
            may_pay_cost(ITS_CONTROLLER, Cost::of_parts(&[CostPart::Life(1)])),
            if_then(if_you_do(), &draw(ITS_CONTROLLER, 1)),
        ])),
        Ability::activated(Cost::of(mana("{4}{B}{B}{B}"), &[CostPart::discard_x()]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(top_of_library_amount(&target_player(), &Amount::X)),
                may_play_any_number_free(you(), Objects::ExiledThisWay),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIX: &str = Card::GixYawgmothPraetor;
    const CREATURE: &str = Prop::Vanilla;

    /// Gix and the seven Swamps that pay for its last ability, with two cards to discard.
    const RAID: Scenario = Scenario::new("raid")
        .battlefield(
            P0,
            &[
                GIX,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .hand(P0, &[Card::Mountain, Card::Mountain]);

    pub const SCENARIOS: &[Scenario] = &[
        RAID.titled(
            "a land and a creature exiled this way are both played as the ability resolves",
        )
        .library(P1, &[Card::Forest, CREATURE, Card::Island])
        .actions(&[
            ME.activates(GIX, 1),
            ME.x(2),
            Resolve,
            ME.has(Zone::Graveyard, Card::Mountain, 2),
            ME.chooses(DecisionKind::CastOffer, Card::Forest),
            ME.chooses(DecisionKind::CastOffer, CREATURE),
            Resolve,
            ME.controls(Card::Forest, 1),
            ME.controls(CREATURE, 1),
            THEM.has_cards(Zone::Library, 1),
        ]),
        RAID.titled("with a land already played this turn, only the spell is offered")
            .library(P1, &[Card::Forest, CREATURE, Card::Island])
            .hand(P0, &[Card::Mountain, Card::Mountain, Card::Plains])
            .actions(&[
                ME.plays(Card::Plains),
                ME.activates(GIX, 1),
                ME.x(2),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, CREATURE),
                Resolve,
                ME.controls(CREATURE, 1),
                ME.controls(Card::Forest, 0),
                THEM.has(Zone::Exile, Card::Forest, 1),
            ]),
        RAID.titled("X is 0 in a spell cast this way")
            .library(P1, &[Card::ChaliceOfTheVoid, Card::Island])
            .interaction(&[Card::ChaliceOfTheVoid])
            .actions(&[
                ME.activates(GIX, 1),
                ME.x(1),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::ChaliceOfTheVoid),
                Resolve,
                ME.controls(Card::ChaliceOfTheVoid, 1),
                ME.counters(Card::ChaliceOfTheVoid, CounterKind::Charge, 0),
            ]),
        Scenario::new("another player's creature that hits your opponent lets its controller pay")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[GIX])
            .battlefield(P1, &[CREATURE])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(CREATURE),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                THEM.yes(),
                THEM.life(19),
                THEM.has(Zone::Hand, Card::Island, 1),
                ME.life(20),
            ]),
    ];
}
