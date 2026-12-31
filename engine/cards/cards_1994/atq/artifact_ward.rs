// Generated from the card store by `just card header`: notes go below the end marker.
//! Artifact Ward {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked by artifact creatures.
//! Prevent all damage that would be dealt to enchanted creature by artifact sources.
//! Enchanted creature can't be the target of abilities from artifact sources.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::ArtifactWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
        )),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Types(Types::ARTIFACT),
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantBeTargetedByAbilities {
                objects: Objects::AttachedTo,
                sources: &Filter::Types(Types::ARTIFACT),
            },
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "its controller's Rod of Ruin can target anything but the enchanted creature",
        )
        .interaction(&[Card::RodOfRuin])
        .battlefield(
            P0,
            &[
                Prop::Vanilla,
                Card::RodOfRuin,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[Prop::GreenCreature])
        .hand(P0, &[Card::ArtifactWard])
        .actions(&[
            ME.casts(Card::ArtifactWard),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.activates(Card::RodOfRuin, 0),
            ME.deciding(DecisionKind::Target, 3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
        Scenario::new("an artifact creature can't block the enchanted creature")
            .interaction(&[Card::SuChi])
            .battlefield(P0, &[Prop::Vanilla, Card::Plains])
            .battlefield(P1, &[Card::SuChi])
            .hand(P0, &[Card::ArtifactWard])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                ME.casts(Card::ArtifactWard),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        Scenario::new(
            "the damage an artifact creature deals to the enchanted creature is prevented",
        )
        .interaction(&[Card::SuChi])
        .battlefield(P0, &[Prop::Vanilla, Card::Plains])
        .battlefield(P1, &[Card::SuChi])
        .hand(P0, &[Card::ArtifactWard])
        .library(P0, &[Card::Plains; 3])
        .library(P1, &[Card::Plains; 3])
        .actions(&[
            ME.casts(Card::ArtifactWard),
            ME.targets(Prop::Vanilla),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Card::SuChi),
            ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
            advance_to(2, TurnStep::PostcombatMain),
            ME.controls(Prop::Vanilla, 1),
            ME.life(20),
        ]),
    ];
}
