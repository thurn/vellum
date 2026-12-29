// Generated from the card store by `just card header`: notes go below the end marker.
//! Casey & Raph, Hotheads {4}{R}
//! Legendary Creature — Mutant Ninja Human Turtle, 4/4
//!
//! When Casey & Raph enter, choose one or both. Each mode must target a different player.
//! • Target player exiles the top card of their library. Until that player's next end step, they
//! may play that card without paying its mana cost.
//! • Target player creates two Treasure tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TREASURE: CardDef = Token::TreasureToken.card();

static MODES: Modal = Modal::choose(
    ModeCount::range(1, 2),
    &[
        Mode::new(
            &sequence(&[
                exile(top_of_library(&target_player(), 1)),
                permit_cast(
                    target_player(),
                    those(),
                    Duration::UntilTheirNextEndStep,
                    CastTerms::PLAIN.played().free(),
                ),
            ]),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &create_tokens(target_player(), &TREASURE, 2),
            &[TargetSpec::player()],
        ),
    ],
)
.distinct_targets();

pub static CARD: CardDef = Printed::CaseyRaphHotheads
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CASEY_RAPH: &str = Card::CaseyRaphHotheads;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Mode 1 targets the opponent and mode 2 targets you; the opponent's permission lasts past
        // your end step so they can cast the exiled card for free on their next turn.
        Scenario::new(
            "Casey & Raph both modes let the opponent cast the exiled card on their turn",
        )
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[CASEY_RAPH])
        .library(P1, &[BEARS, Card::Forest])
        .actions(&[
            ME.casts(CASEY_RAPH),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.targets_player(THEM),
            Resolve,
            ME.controls(Token::TreasureToken.name, 2),
            THEM.has(Zone::Exile, BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
        // Mode 1 targeting you lets you play an exiled land on your turn.
        Scenario::new("Casey & Raph mode 1 lets the targeted player play an exiled land")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[CASEY_RAPH])
            .library(P0, &[Card::Mountain, BEARS])
            .actions(&[
                ME.casts(CASEY_RAPH),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Exile, Card::Mountain, 1),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 6),
            ]),
        // The opponent's permission ends at their next end step and does not last into the turn
        // after.
        Scenario::new("Casey & Raph permission expires at the targeted player's next end step")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[CASEY_RAPH])
            .library(P1, &[BEARS, Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(CASEY_RAPH),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Exile, BEARS, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::PrecombatMain),
                // Only Pass and playing a drawn Forest are offered; the exiled Grizzly Bears
                // permission expired at P1's end step on turn 2.
                THEM.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
