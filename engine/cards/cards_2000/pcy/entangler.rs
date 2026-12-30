// Generated from the card store by `just card header`: notes go below the end marker.
//! Entangler {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can block any number of creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Entangler
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            what: Governed::BlockAnyNumber(Objects::AttachedTo),
            when: When::AsUsual,
            players: Players::You,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_scenario_types::advance_to;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The enchanted creature blocks two attackers at once")
                .hand(P0, &[Card::Entangler])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Prop::Vanilla,
                        Card::SavannahLions,
                    ],
                )
                .battlefield(P1, &[Card::GrizzlyBears])
                .actions(&[
                    ME.casts(Card::Entangler),
                    ME.targets(Card::GrizzlyBears),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.attacks_with(Card::SavannahLions),
                    THEM.chooses(DecisionKind::Blocker, Card::GrizzlyBears),
                    THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                    THEM.chooses(DecisionKind::Blocker, Card::GrizzlyBears),
                    THEM.chooses(DecisionKind::DamageDivision, Card::SavannahLions),
                    THEM.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                    advance_to(1, TurnStep::CombatDamage),
                    THEM.life(20),
                    ME.has(Zone::Graveyard, Card::SavannahLions, 1),
                ]),
        ];
}
