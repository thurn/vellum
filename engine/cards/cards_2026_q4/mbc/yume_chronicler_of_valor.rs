// Generated from the card store by `just card header`: notes go below the end marker.
//! Yume, Chronicler of Valor {1}{W}
//! Legendary Creature — Human Druid, 1/2
//!
//! The first spell you cast during each of your turns has assist. When you cast that spell, if
//! another player spent mana to cast it, you and that player each draw a card. (As you cast a spell
//! with assist, you may choose another player. They may pay some or all of the generic mana in the
//! spell's cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The first spell you cast ... has assist."
static FIRST_ASSISTED: RuleChange = RuleChange::first_spell_has_assist(Filter::Any);

/// "When you cast that spell", the first of your turn.
static CASTS_FIRST: Trigger =
    Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1));

pub static CARD: CardDef = Printed::YumeChroniclerOfValor
    .abilities(&[
        Ability::rule_change(&FIRST_ASSISTED).only_if(&Condition::TurnOf(Players::You)),
        Ability::triggered(&CASTS_FIRST)
            .triggers_while(&Condition::All(&[
                Condition::TurnOf(Players::You),
                Condition::AnotherPlayerSpentManaToCast,
            ]))
            .effect(&draw(Players::YouAndThatPlayer, 1))
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YUME: &str = Card::YumeChroniclerOfValor;
    /// A creature spell for {1}{U}.
    const SPELL: &str = Prop::Vanilla;
    const ISLAND: &str = Card::Island;

    /// Three players, each with cards to draw, of whom `P2` has the most mana to help with.
    const THREE: Scenario = Scenario::setup()
        .seats(3)
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .library(P2, &[ISLAND; 4])
        .battlefield(P1, &[ISLAND; 2])
        .battlefield(P2, &[ISLAND; 2]);

    const ASKS: DecisionKind = DecisionKind::ChooseObject;

    pub const SCENARIOS: &[Scenario] = &[
        THREE
            .titled(
                "the opponent who pays for your first spell draws with you, and the other doesn't",
            )
            .battlefield(P0, &[YUME, ISLAND])
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                ME.answers(ASKS, Pick::Player { player: P2 }),
                Player(P2).chooses_number(1),
                stack(2),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 0),
                Player(P2).has_cards(Zone::Hand, 1),
                ME.tapped(ISLAND, 1),
                THEM.tapped(ISLAND, 0),
                Player(P2).tapped(ISLAND, 1),
                Resolve,
                ME.controls(SPELL, 1),
            ]),
        THREE
            .titled("nobody draws when you pay for the spell alone")
            .battlefield(P0, &[YUME, ISLAND, ISLAND])
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                ME.answers(ASKS, Pick::Done),
                stack(1),
                Resolve,
                ME.controls(SPELL, 1),
                ME.has_cards(Zone::Hand, 0),
                THEM.has_cards(Zone::Hand, 0),
                Player(P2).has_cards(Zone::Hand, 0),
            ]),
        THREE
            .titled("nobody draws when the player you chose pays nothing")
            .battlefield(P0, &[YUME, ISLAND, ISLAND])
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                ME.answers(ASKS, Pick::Player { player: P1 }),
                THEM.chooses_number(0),
                stack(1),
                ME.tapped(ISLAND, 2),
                Resolve,
                ME.controls(SPELL, 1),
                ME.has_cards(Zone::Hand, 0),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        THREE
            .titled("your second spell of the turn has no assist")
            .battlefield(P0, &[YUME, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SPELL, SPELL])
            .actions(&[
                ME.casts(SPELL),
                ME.answers(ASKS, Pick::Player { player: P2 }),
                Player(P2).chooses_number(1),
                Resolve,
                Resolve,
                ME.casts(SPELL),
                stack(1),
                ME.tapped(ISLAND, 3),
                Player(P2).tapped(ISLAND, 1),
                Resolve,
                ME.controls(SPELL, 2),
                Player(P2).has_cards(Zone::Hand, 1),
            ]),
        THREE
            .titled("both players still draw once the spell has been countered")
            .battlefield(P0, &[YUME, ISLAND])
            .hand(P0, &[SPELL])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.casts(SPELL),
                ME.answers(ASKS, Pick::Player { player: P2 }),
                Player(P2).chooses_number(1),
                THEM.casts(Prop::Instant),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.has(Zone::Graveyard, SPELL, 1),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 0),
                Player(P2).has_cards(Zone::Hand, 1),
            ]),
        THREE
            .titled("a spell cast on another player's turn has no assist")
            .battlefield(P0, &[YUME, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Prop::FlashCreature])
            .at(2, P1, TurnStep::Upkeep)
            .actions(&[
                ME.casts(Prop::FlashCreature),
                ME.tapped(Card::Swamp, 3),
                THEM.tapped(ISLAND, 0),
                Player(P2).tapped(ISLAND, 0),
                ME.controls(Prop::FlashCreature, 1),
            ]),
    ];
}
