// Generated from the card store by `just card header`: notes go below the end marker.
//! Weathered Sentinels {3}
//! Artifact Creature — Wall, 2/5
//!
//! Defender, reach, vigilance, trample
//! This creature can attack players who attacked you during their last turn as though it didn't
//! have defender.
//! Whenever this creature attacks, it gets +3/+3 and gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACK_DESPITE_DEFENDER: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackDespiteDefenderAgainst(Players::DefendingPlayer),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WeatheredSentinels
    .keywords(
        Keywords::DEFENDER
            .union(Keywords::REACH)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&ATTACK_DESPITE_DEFENDER)
            .only_if(&Condition::AttackedYouLastTurn(Players::DefendingPlayer)),
        whenever_attacks(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SENTINELS: &str = Card::WeatheredSentinels;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cannot attack an opponent who did not attack you on their last turn")
            .battlefield(P0, &[SENTINELS])
            .actions(&[advance_to(1, TurnStep::PostcombatMain), THEM.life(20)]),
        Scenario::new("Attacks an opponent who attacked you on their last turn and gets +3/+3")
            .battlefield(P0, &[SENTINELS])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Plains; 2])
            .library(P1, &[Card::Plains; 2])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SENTINELS),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.life(18),
            ]),
        Scenario::new(
            "In a three-player game, can attack only the opponent who attacked you last turn",
        )
        .seats(3)
        .battlefield(P0, &[SENTINELS])
        .battlefield(P1, &[Prop::Vanilla])
        .battlefield(P2, &[Prop::Vanilla])
        .library(P0, &[Card::Plains; 3])
        .library(P1, &[Card::Plains; 3])
        .library(P2, &[Card::Plains; 3])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(Prop::Vanilla),
            Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(3, TurnStep::BeginningOfCombat),
            Player(P2).passes(),
            Player(P2).attacks_with(Prop::Vanilla),
            Player(P2).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SENTINELS),
            advance_to(4, TurnStep::PostcombatMain),
            Player(P1).life(13),
            Player(P2).life(20),
        ]),
        Scenario::new(
            "Extra turn before opponent takes another turn still counts their last attack",
        )
        .interaction(&[Card::TimeWalk])
        .battlefield(P0, &[SENTINELS, Card::Island, Card::Island])
        .hand(P0, &[Card::TimeWalk])
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::Vanilla),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(Card::TimeWalk),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SENTINELS),
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SENTINELS),
            advance_to(4, TurnStep::PostcombatMain),
            THEM.life(10),
        ]),
    ];
}
