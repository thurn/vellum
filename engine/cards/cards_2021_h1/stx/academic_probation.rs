// Generated from the card store by `just card header`: notes go below the end marker.
//! Academic Probation {1}{W}
//! Sorcery — Lesson
//!
//! Choose one —
//! • Choose a nonland card name. Opponents can't cast spells with the chosen name until your next
//! turn.
//! • Choose target nonland permanent. Until your next turn, it can't attack or block, and its
//! activated abilities can't be activated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            choose_name_among(you(), &nonland()),
            change_rule(
                &RuleChange {
                    players: Players::EachOpponent,
                    what: Governed::CastNamed(Named::SpellChosen),
                    when: When::Never,
                },
                Duration::UntilYourNextTurn,
            ),
        ]),
        &[],
    ),
    Mode::new(
        &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Detain(
            target(),
        ))),
        &[TargetSpec::permanent(nonland())],
    ),
]);

pub static CARD: CardDef = Printed::AcademicProbation
    .abilities(&[Ability::modal(&MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PROBATION: &str = Card::AcademicProbation;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // No nonland permanent can be a target, so the first mode is chosen without a question.
        // The caster may still cast the named card, and an opponent may again from the caster's
        // next turn on.
        Scenario::new("Academic Probation stops only opponents casting the name, until your turn")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Plains, Card::Island, Card::Mountain])
            .hand(P0, &[PROBATION, BOLT])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(PROBATION),
                Resolve,
                ME.names(BOLT),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.life(17),
                // P1 may pass or play the Island drawn, and not cast Bolt.
                THEM.deciding(DecisionKind::Priority, 2),
                advance_to(3, TurnStep::PrecombatMain),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                advance_to(3, TurnStep::PostcombatMain),
                ME.life(17),
            ]),
        Scenario::new("Academic Probation stops a permanent attacking until your next turn")
            .battlefield(P0, &[Card::Plains, Card::Island])
            .hand(P0, &[PROBATION])
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(PROBATION),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets(Prop::Flier),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                // Only the other creature can attack.
                THEM.attacks_with(Prop::Vanilla),
                THEM.tapped(Prop::Flier, 0),
                THEM.tapped(Prop::Vanilla, 1),
                ME.life(18),
            ]),
    ];
}
