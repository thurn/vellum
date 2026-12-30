// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Warcraft {2}{R/W}{R/W}
//! Instant
//!
//! Cast this spell only before attackers are declared.
//! You choose which creatures attack this turn.
//! You choose which creatures block this turn and how those creatures block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You choose which creatures attack this turn."
static YOU_CHOOSE_ATTACKERS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::ChooseAttackers(Players::You),
    when: When::AsUsual,
};

/// "You choose which creatures block this turn and how those creatures block."
static YOU_CHOOSE_BLOCKS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::ChooseBlocks(Players::You),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MasterWarcraft
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
    })
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(&YOU_CHOOSE_ATTACKERS, Duration::EndOfTurn),
        change_rule(&YOU_CHOOSE_BLOCKS, Duration::EndOfTurn),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WARCRAFT: &str = Card::MasterWarcraft;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Master Warcraft's caster chooses the opponent's attackers")
            .battlefield(P0, &[Card::Plains; 4])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .hand(P0, &[WARCRAFT])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.casts(WARCRAFT),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.chooses(DecisionKind::Attacker, Prop::GreenCreature),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.tapped(Prop::GreenCreature, 1),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("Master Warcraft's caster chooses the opponent's blocks on their own turn")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[WARCRAFT])
            .actions(&[
                ME.casts(WARCRAFT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Master Warcraft's caster blocks with an opponent's creature")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
            .hand(P0, &[WARCRAFT])
            .actions(&[
                ME.casts(WARCRAFT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::Flier),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::GreenWhiteCreature, 1),
                ME.controls(Prop::Vanilla, 0),
                THEM.life(17),
            ]),
    ];
}
