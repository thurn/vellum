// Generated from the card store by `just card header`: notes go below the end marker.
//! Triton Tactics {U}
//! Instant
//!
//! Up to two target creatures each get +0/+3 until end of turn. Untap those creatures. At this
//! turn's next end of combat, tap each creature that was blocked by one of those creatures this
//! turn and it doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TritonTactics
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(0, 3)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sequence(&[
                Effect::Tap(Objects::BlockedEarlierBy(&carried_object())),
                skip_next_untap(Objects::BlockedEarlierBy(&carried_object())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TACTICS: &str = Card::TritonTactics;
    /// Deathtouch kills its blocker through the +0/+3.
    const RATS: &str = Card::TyphoidRats;

    /// A creature that was blocked stays tapped through its controller's next untap step, even
    /// though its blocker died before the end of combat.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Triton Tactics taps what a targeted blocker that died had blocked")
            .battlefield(P0, &[RATS])
            .battlefield(P1, &[Prop::ColorlessCreature, Card::Island])
            .hand(P1, &[TACTICS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(RATS),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                THEM.casts(TACTICS),
                THEM.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                THEM.targets(Prop::ColorlessCreature),
                advance_to(3, TurnStep::Upkeep),
                THEM.controls(Prop::ColorlessCreature, 0),
                ME.tapped(RATS, 1),
            ]),
        Scenario::new("Triton Tactics with one of two blockers dead taps both creatures blocked")
            .battlefield(P0, &[RATS, Prop::GreenWhiteCreature])
            .battlefield(
                P1,
                &[Prop::ColorlessCreature, Prop::GreenCreature, Card::Island],
            )
            .hand(P1, &[TACTICS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(RATS),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                THEM.chooses(DecisionKind::BlockTarget, RATS),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                THEM.casts(TACTICS),
                THEM.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                THEM.targets(Prop::ColorlessCreature),
                THEM.targets(Prop::GreenCreature),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                THEM.controls(Prop::ColorlessCreature, 0),
                THEM.controls(Prop::GreenCreature, 1),
                ME.tapped(RATS, 1),
                ME.tapped(Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Triton Tactics keeps a creature its target blocked from untapping")
            .interaction(&[Card::Soulmender, Card::SilvercoatLion])
            .at(1, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[Card::Island, Card::Soulmender])
            .hand(P0, &[Card::TritonTactics])
            .battlefield(P1, &[Card::SilvercoatLion])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Card::SilvercoatLion),
                ME.casts(Card::TritonTactics),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                ME.targets(Card::Soulmender),
                Resolve,
                THEM.passes(),
                ME.passes(),
                ME.chooses(DecisionKind::Blocker, Card::Soulmender),
                advance_to(2, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.tapped(Card::SilvercoatLion, 1),
                ME.pt(Card::Soulmender, 1, 1),
            ]),
    ];
}
