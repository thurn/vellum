// Generated from the card store by `just card header`: notes go below the end marker.
//! Kashi-Tribe Warriors {3}{G}{G}
//! Creature — Snake Warrior, 2/4
//!
//! Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KashiTribeWarriors
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(Objects::TriggeredOn),
            skip_next_untap(Objects::TriggeredOn),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KASHI: &str = Card::KashiTribeWarriors;
    const WOLF: &str = Prop::GreenWhiteCreature;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[KASHI])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("A blocker it deals combat damage to is tapped")
            .battlefield(P1, &[WOLF])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KASHI),
                THEM.chooses(DecisionKind::Blocker, WOLF),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                THEM.tapped(WOLF, 1),
            ]),
        setup("An attacker it blocks stays tapped through its controller's next untap step")
            .battlefield(P1, &[WOLF])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(WOLF),
                ME.chooses(DecisionKind::Blocker, KASHI),
                advance_to(2, TurnStep::CombatDamage),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(4, TurnStep::Upkeep),
                THEM.tapped(WOLF, 1),
            ]),
        // Each creature dealt damage is an occurrence of its own (see CR 603.2c).
        setup("Blocked by two creatures, it triggers once for each")
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KASHI),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                ME.chooses(DecisionKind::DamageDivision, Prop::Flier),
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: KASHI,
                        ability: 0,
                    },
                ),
                advance_to(1, TurnStep::CombatDamage),
                stack(2),
            ]),
        setup("Combat damage to a player does nothing")
            .battlefield(P1, &[WOLF])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KASHI),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(18),
                stack(0),
                THEM.tapped(WOLF, 0),
            ]),
    ];
}
