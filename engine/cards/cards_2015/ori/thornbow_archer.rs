// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornbow Archer {B}
//! Creature — Elf Archer, 1/2
//!
//! Whenever this creature attacks, each opponent who doesn't control an Elf loses 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent who doesn't control an Elf", asked of each opponent in turn.
const NO_ELF: Condition = Condition::Not(&Condition::Compare(
    Amount::Count(&permanents_controlled_by(
        &Players::ThatPlayer,
        Filter::Subtype(Subtype::Elf),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
));

pub static CARD: CardDef = Printed::ThornbowArcher
    .abilities(&[whenever_attacks(&Effect::ForEachPlayer {
        players: Players::EachOpponent,
        starting_with_you: false,
        effect: &Effect::If {
            condition: NO_ELF,
            then: &lose_life(that_player(), 1),
            otherwise: None,
        },
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHER: &str = Card::ThornbowArcher;
    const ELF: &str = Card::LlanowarElves;
    const TURN_AGAINST: &str = Card::TurnAgainst;
    const MOUNTAIN: &str = Card::Mountain;

    const TABLE: Scenario = Scenario::setup()
        .seats(3)
        .interaction(&[ELF])
        .at(1, P0, TurnStep::Upkeep)
        .library(P0, &[Card::Plains; 3])
        .library(P1, &[Card::Plains; 3])
        .library(P2, &[Card::Plains; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("only an opponent with no Elf loses life, in each combat")
            .battlefield(P0, &[ARCHER])
            .battlefield(P1, &[ELF])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ARCHER),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                Resolve,
                THEM.life(20),
                Player(P2).life(19),
                ME.life(20),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(4, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ARCHER),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Resolve,
                THEM.life(19),
                Player(P2).life(18),
            ]),
        TABLE
            .titled("an opponent who takes your Elf controls an Elf")
            .interaction(&[ELF, TURN_AGAINST])
            .battlefield(P0, &[ARCHER, ELF])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P1, &[TURN_AGAINST])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(ARCHER),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                ME.done_attacking(),
                THEM.casts(TURN_AGAINST),
                THEM.targets(ELF),
                Resolve,
                THEM.controls(ELF, 1),
                THEM.life(20),
                Player(P2).life(19),
            ]),
    ];
}
