// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of the Weird {3}{B}
//! Creature — Goblin Berserker, 5/5
//!
//! As an additional cost to cast this spell, behold a Goblin and exile it. (Exile a Goblin you
//! control or a Goblin card from your hand.)
//! Pay 1 life, Blight 2: Target opponent blights 2. Activate only as a sorcery.
//! When this creature leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ChampionOfTheWeird
    .additional_cost(&[CostPart::behold_and_exile(&Filter::Subtype(
        Subtype::Goblin,
    ))])
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(1), CostPart::blight(2)]))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&Effect::Keyword(&KeywordEffect::Blight {
                player: Players::Target(SpecIx::new(0)),
                count: Amount::Fixed(2),
            })),
        when_leaves(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WEIRD: &str = Card::ChampionOfTheWeird;
    const GOBLIN: &str = Card::MoggFanatic;
    const GOBLIN_TOKEN: &str = Token::GoblinToken.name;
    const WAR_MARSHAL: &str = Card::MoggWarMarshal;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Champion of the Weird exiles a Goblin from hand and returns it when leaving",
        )
        .interaction(&[GOBLIN, Card::Unsummon])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Island,
            ],
        )
        .hand(P0, &[WEIRD, GOBLIN, Card::Unsummon])
        .actions(&[
            ME.casts(WEIRD),
            ME.has(Zone::Exile, GOBLIN, 1),
            Resolve,
            ME.controls(WEIRD, 1),
            ME.casts(Card::Unsummon),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, GOBLIN, 1),
            ME.has(Zone::Hand, WEIRD, 1),
        ]),
        Scenario::new("A Goblin token exiled for Champion of the Weird never returns")
            .interaction(&[Card::Unsummon, GOBLIN_TOKEN, WAR_MARSHAL])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                ],
            )
            .permanents(
                P0,
                &[
                    Permanent::token(GOBLIN_TOKEN),
                    Permanent::token(GOBLIN_TOKEN),
                ],
            )
            .hand(P0, &[WEIRD, Card::Unsummon])
            .graveyard(P1, &[WAR_MARSHAL])
            .actions(&[
                ME.casts(WEIRD),
                ME.controls(GOBLIN_TOKEN, 1),
                Resolve,
                ME.casts(Card::Unsummon),
                ME.targets(WEIRD),
                Resolve,
                Resolve,
                ME.controls(GOBLIN_TOKEN, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new(
            "Champion of the Weird pays life and blights to make only the targeted opponent blight",
        )
        .seats(3)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[WEIRD])
        .battlefield(P1, &[Card::HillGiant])
        .battlefield(P2, &[Card::HillGiant])
        .actions(&[
            ME.activates(WEIRD, 0),
            ME.targets_player(Player(P1)),
            ME.life(19),
            ME.counters(WEIRD, CounterKind::MinusOne, 2),
            Resolve,
            Player(P1).counters(Card::HillGiant, CounterKind::MinusOne, 2),
            Player(P2).counters(Card::HillGiant, CounterKind::MinusOne, 0),
        ]),
        Scenario::new("An exiled Goblin owned by an opponent returns to that opponent's hand")
            .interaction(&[GOBLIN, Card::ActOfTreason, Card::Unsummon])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .hand(P0, &[WEIRD, Card::ActOfTreason, Card::Unsummon])
            .battlefield(P1, &[GOBLIN])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.controls(GOBLIN, 1),
                ME.casts(WEIRD),
                THEM.has(Zone::Exile, GOBLIN, 1),
                Resolve,
                ME.casts(Card::Unsummon),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, GOBLIN, 1),
                ME.has(Zone::Hand, GOBLIN, 0),
            ]),
    ];
}
