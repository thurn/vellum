// Generated from the card store by `just card header`: notes go below the end marker.
//! Craw Giant {3}{G}{G}{G}{G}
//! Creature — Giant, 6/4
//!
//! Trample
//! Rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrawGiant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rampage(2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIANT: &str = Card::CrawGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // Rampage triggers only when this creature becomes blocked: not when it blocks, and
        // not when another attacker becomes blocked.
        Scenario::new("Craw Giant blocking triggers no rampage")
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[GIANT])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                ME.chooses(DecisionKind::Blocker, GIANT),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
            ]),
        Scenario::new("Craw Giant gets nothing when another attacker becomes blocked")
            .battlefield(P0, &[GIANT, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GIANT),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
            ]),
        // Rampage counts only the blockers beyond the first: one blocker gives nothing.
        Scenario::new("Craw Giant blocked by one creature gets no bonus")
            .battlefield(P0, &[GIANT])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GIANT),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.pt(GIANT, 6, 4),
            ]),
        // Two blockers give +2/+2, which lasts until end of turn.
        Scenario::new("Craw Giant blocked by two creatures gets +2/+2 until end of turn")
            .battlefield(P0, &[GIANT])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GIANT),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.pt(GIANT, 8, 6),
                ME.passes(),
                ME.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(GIANT, 6, 4),
            ]),
    ];
}
