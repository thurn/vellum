// Generated from the card store by `just card header`: notes go below the end marker.
//! Iona's Blessing {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2, has vigilance, and can block an additional creature each combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IonasBlessing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::AttachedTo, 1),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The extra block is the enchanted creature's alone: the Lions beside it block once.
        Scenario::new("another creature beside an Iona's Blessing blocks only one attacker")
            .interaction(&[Card::SavannahLions])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::SavannahLions,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(
                P1,
                &[Prop::GreenCreature, Card::GrizzlyBears, Card::HillGiant],
            )
            .hand(P0, &[Card::IonasBlessing])
            .actions(&[
                ME.casts(Card::IonasBlessing),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.attacks_with(Card::GrizzlyBears),
                THEM.attacks_with(Card::HillGiant),
                ME.chooses(DecisionKind::Blocker, Card::SavannahLions),
                ME.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
                ME.chooses(DecisionKind::BlockTarget, Card::GrizzlyBears),
                ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
                ME.chooses(DecisionKind::BlockTarget, Card::HillGiant),
                THEM.chooses(DecisionKind::DamageDivision, Card::SavannahLions),
                ME.chooses(DecisionKind::DamageDivision, Card::HillGiant),
                advance_to(2, TurnStep::CombatDamage),
                // The green attacker tramples over the Lions.
                ME.life(18),
            ]),
    ];
}
