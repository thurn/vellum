// Generated from the card store by `just card header`: notes go below the end marker.
//! Leeching Sliver {1}{B}
//! Creature — Sliver, 1/1
//!
//! Whenever a Sliver you control attacks, defending player loses 1 life.
// End of the generated card header.

use crate::prelude::*;

const SLIVER_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Sliver),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LeechingSliver
    .abilities(&[Ability::triggered(&SLIVER_ATTACKS).effect(&lose_life(defending_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEECHING: &str = Card::LeechingSliver;
    const MUSCLE: &str = Card::MuscleSliver;
    const INTIMIDATOR: &str = Card::BoldwyrIntimidator;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two Leeching Slivers each trigger for both attacking Slivers")
            .interaction(&[Card::BelligerentSliver, Card::MetallicSliver])
            .battlefield(
                P0,
                &[
                    LEECHING,
                    LEECHING,
                    Card::BelligerentSliver,
                    Card::MetallicSliver,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::BelligerentSliver),
                ME.attacks_with(Card::MetallicSliver),
                ME.done_attacking(),
                ME.chooses(DecisionKind::TriggerOrder, LEECHING),
                ME.chooses(DecisionKind::TriggerOrder, LEECHING),
                ME.chooses(DecisionKind::TriggerOrder, LEECHING),
                advance_to(1, TurnStep::DeclareBlockers),
                THEM.life(16),
                advance_to(1, TurnStep::PostcombatMain),
                // Four triggers and three combat damage.
                THEM.life(13),
            ]),
        Scenario::new("Leeching Sliver as a Coward triggers for another Sliver's attack alone")
            .interaction(&[INTIMIDATOR, MUSCLE])
            .battlefield(P0, &[LEECHING, MUSCLE])
            .battlefield(P1, &[INTIMIDATOR, Card::Mountain])
            .actions(&[
                THEM.activates(INTIMIDATOR, 1),
                THEM.targets(LEECHING),
                ME.has_subtype(LEECHING, Subtype::Sliver, false),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LEECHING),
                ME.attacks_with(MUSCLE),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                // One trigger, 1 combat damage from the Coward and 2 from the Sliver.
                THEM.life(16),
            ]),
        Scenario::new("Leeching Sliver ignores an opponent's attacking Sliver")
            .interaction(&[MUSCLE])
            .battlefield(P0, &[LEECHING])
            .battlefield(P1, &[MUSCLE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(MUSCLE),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
                THEM.life(20),
            ]),
    ];
}
