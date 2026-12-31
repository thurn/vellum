// Generated from the card store by `just card header`: notes go below the end marker.
//! Baron Helmut Zemo {B}{B}{B}
//! Legendary Creature — Human Noble Villain, 3/3
//!
//! Whenever you cast a black spell from your hand, Baron Helmut Zemo connives.
//! Boast — Exile any number of black cards from your graveyard with fifteen or more black mana
//! symbols among their mana costs: Copy those exiled cards. You may cast up to three of the copies
//! without paying their mana costs. (Activate only if this creature attacked this turn and only
//! once each turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaronHelmutZemo
    .abilities(&[
        Ability::triggered(
            &const { Trigger::casts_from(Players::You, Filter::Colors(Colors::BLACK), Zone::Hand) },
        )
        .effect(&connives(this())),
        Ability::activated(Cost::of_parts(&[CostPart::exile_with_mana_symbols(
            15,
            Colors::BLACK,
            Filter::Colors(Colors::BLACK),
        )]))
        .boast()
        .effect(&may_cast_copies_free_up_to(
            Players::You,
            Objects::Paid(CostAction::Exile),
            3,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZEMO: &str = Card::BaronHelmutZemo;
    // {B}{B}{B}{B}, so four of them have sixteen black mana symbols and three have twelve.
    const OBLITERATOR: &str = Card::PhyrexianObliterator;
    const THREE_BLACK: &str = Card::BaronHelmutZemo;
    const TWO_BLACK: &str = Card::BlackKnight;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zemo's boast exiles fifteen black symbols and casts three copies")
            .interaction(&[OBLITERATOR])
            .battlefield(P0, &[ZEMO])
            .graveyard(P0, &[OBLITERATOR; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZEMO),
                ME.activates(ZEMO, 1),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, OBLITERATOR),
                ME.chooses(DecisionKind::CastOffer, OBLITERATOR),
                ME.chooses(DecisionKind::CastOffer, OBLITERATOR),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(OBLITERATOR, 3),
                ME.has(Zone::Exile, OBLITERATOR, 4),
            ]),
        // {1}{B}{B}{B} and three {B}{B}{B}{B} have fifteen.
        Scenario::new("fifteen black symbols pay Zemo's boast")
            .interaction(&[OBLITERATOR])
            .battlefield(P0, &[ZEMO, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Prop::Removal])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P0, &[OBLITERATOR, OBLITERATOR, OBLITERATOR, THREE_BLACK])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZEMO),
                ME.can_activate(ZEMO, true),
            ]),
        Scenario::new("fourteen black symbols do not pay Zemo's boast")
            .interaction(&[OBLITERATOR, TWO_BLACK])
            .battlefield(P0, &[ZEMO, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Prop::Removal])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P0, &[OBLITERATOR, OBLITERATOR, OBLITERATOR, TWO_BLACK])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZEMO),
                ME.can_activate(ZEMO, false),
            ]),
        Scenario::new("twelve black symbols do not pay Zemo's boast")
            .interaction(&[OBLITERATOR])
            .battlefield(P0, &[ZEMO, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Prop::Removal])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P0, &[OBLITERATOR; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZEMO),
                ME.can_activate(ZEMO, false),
            ]),
        Scenario::new("Baron Helmut Zemo connives when Taste of Blood is cast")
            .interaction(&[Card::TasteOfBlood])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::BaronHelmutZemo, Card::Swamp])
            .hand(P0, &[Card::TasteOfBlood])
            .library(
                P0,
                &[
                    Card::GrizzlyBears,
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
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::TasteOfBlood),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 21,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::BaronHelmutZemo,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];
}
