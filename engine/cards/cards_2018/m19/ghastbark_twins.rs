// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastbark Twins {5}{G}{G}
//! Creature — Treefolk, 7/7
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! This creature can block an additional creature each combat.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastbarkTwins
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAdditional(Objects::This, 1),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The third attacker is offered no block, so it gets through.
        Scenario::new("Ghastbark Twins blocks two attackers and not a third")
            .interaction(&[Card::SavannahLions])
            .battlefield(
                P0,
                &[Prop::Vanilla, Card::SavannahLions, Prop::GreenCreature],
            )
            .battlefield(P1, &[Card::GhastbarkTwins])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Card::SavannahLions),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Card::GhastbarkTwins),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Card::GhastbarkTwins),
                THEM.chooses(DecisionKind::BlockTarget, Card::SavannahLions),
                THEM.chooses(DecisionKind::DamageDivision, Card::SavannahLions),
                THEM.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(18),
            ]),
        // The Twins' extra block is theirs alone: the Lions beside them block once.
        Scenario::new("another creature beside Ghastbark Twins blocks only one attacker")
            .interaction(&[Card::SavannahLions])
            .battlefield(
                P0,
                &[Prop::Vanilla, Prop::GreenCreature, Card::GrizzlyBears],
            )
            .battlefield(P1, &[Card::GhastbarkTwins, Card::SavannahLions])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::GreenCreature),
                ME.attacks_with(Card::GrizzlyBears),
                THEM.chooses(DecisionKind::Blocker, Card::SavannahLions),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Card::GhastbarkTwins),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Card::GhastbarkTwins),
                THEM.chooses(DecisionKind::BlockTarget, Card::GrizzlyBears),
                THEM.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                THEM.chooses(DecisionKind::DamageDivision, Card::GrizzlyBears),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(20),
            ]),
    ];
}
