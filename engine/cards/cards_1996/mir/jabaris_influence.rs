// Generated from the card store by `just card header`: notes go below the end marker.
//! Jabari's Influence {3}{W}{W}
//! Instant
//!
//! Cast this spell only after combat.
//! Gain control of target nonartifact, nonblack creature that attacked you this turn and put a
//! -1/-0 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The second main phase and the ending phase, but no later combat phase of the same turn.
static AFTER_COMBAT: Condition = Condition::Any(&[
    during(None, TurnPoint::Step(TurnStep::PostcombatMain)),
    during(None, TurnPoint::Phase(TurnPhase::Ending)),
]);

pub static CARD: CardDef = Printed::JabarisInfluence
    .cast_only_if(&AFTER_COMBAT)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
            Filter::Types(Types::CREATURE),
            Filter::AttackedYouThisTurn,
        ])))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            add_counters(target(), CounterKind::MinusOneMinusZero, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INFLUENCE: &str = Card::JabarisInfluence;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only a creature that attacked you can be taken, for good")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .hand(P0, &[INFLUENCE])
            .library(P0, &[PLAINS; 4])
            .library(P1, &[PLAINS; 4])
            .library(P2, &[PLAINS; 4])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.passes(),
                // The only legal target is chosen without a question.
                ME.casts(INFLUENCE),
                ME.controls(Prop::Vanilla, 1),
                ME.pt(Prop::Vanilla, 1, 1),
                ME.counters(Prop::Vanilla, CounterKind::MinusOneMinusZero, 1),
                THEM.controls(Prop::GreenCreature, 1),
                advance_to(4, TurnStep::PrecombatMain),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("A creature that attacked your planeswalker didn't attack you")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, Prop::Planeswalker],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .hand(P0, &[INFLUENCE])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.passes(),
                // The only legal target is chosen without a question.
                ME.casts(INFLUENCE),
                ME.controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
