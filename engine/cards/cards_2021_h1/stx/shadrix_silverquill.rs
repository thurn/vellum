// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadrix Silverquill {3}{W}{B}
//! Legendary Creature — Elder Dragon, 2/5
//!
//! Flying, double strike
//! At the beginning of combat on your turn, you may choose two. Each mode must target a different
//! player.
//! • Target player creates a 2/1 white and black Inkling creature token with flying.
//! • Target player draws a card and loses 1 life.
//! • Target player puts a +1/+1 counter on each creature they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

static MODES: Modal = Modal::choose(
    ModeCount::exactly(2).or_none(),
    &[
        Mode::new(
            &create_tokens(target_player(), &INKLING, 1),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &sequence(&[draw(target_player(), 1), lose_life(target_player(), 1)]),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &player_adds_counters(
                target_player(),
                permanents_controlled_by(&target_player(), creature()),
                CounterKind::PlusOne,
                1,
            ),
            &[TargetSpec::player()],
        ),
    ],
)
.distinct_targets();

pub static CARD: CardDef = Printed::ShadrixSilverquill
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .choosing(&MODES),
    ])
    .card()
    .creating(&[&INKLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHADRIX: &str = Card::ShadrixSilverquill;
    const BEAR: &str = Card::GrizzlyBears;
    const MENTOR: &str = Card::ExemplarOfLight;
    const INKLING: &str = "Inkling Token";

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[SHADRIX])
        .battlefield(P1, &[BEAR])
        .library(P0, &[Card::Plains; 4])
        .library(P1, &[Card::Plains; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Shadrix Silverquill's modes go to different players")
            .actions(&[
                mode(0),
                mode(2),
                ME.targets_player(ME),
                Resolve,
                ME.controls(INKLING, 1),
                THEM.pt(BEAR, 3, 3),
            ]),
        BASE.titled("Shadrix Silverquill's targeted player is the one who puts the counters")
            .battlefield(P1, &[MENTOR])
            .interaction(&[MENTOR])
            .actions(&[
                mode(0),
                mode(2),
                ME.targets_player(ME),
                Resolve,
                THEM.pt(MENTOR, 4, 4),
                Resolve,
                THEM.has(Zone::Hand, Card::Plains, 1),
            ]),
        BASE.titled("Shadrix Silverquill's controller may choose no mode")
            .actions(&[
                ME.answers(DecisionKind::Mode, Pick::Pass),
                ME.controls(INKLING, 0),
            ]),
    ];
}
