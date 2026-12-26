// Generated from the card store by `just card header`: notes go below the end marker.
//! Admiral Beckett Brass {1}{U}{B}{R}
//! Legendary Creature — Human Pirate, 3/3
//!
//! Other Pirates you control get +1/+1.
//! At the beginning of your end step, gain control of target nonland permanent controlled by a
//! player who was dealt combat damage by three or more Pirates this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target nonland permanent controlled by a player who was dealt combat damage by three or more
/// Pirates this turn."
static PLUNDERED: Filter = Filter::All(&[
    nonland(),
    Filter::ControlledByDealtCombatDamageBy {
        sources: &Filter::Subtype(Subtype::Pirate),
        at_least: 3,
    },
]);

pub static CARD: CardDef = Printed::AdmiralBeckettBrass
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Pirate),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::permanent(PLUNDERED))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRASS: &str = Card::AdmiralBeckettBrass;
    const PIRATES: &str = Card::CloudPirates;
    const BOLT: &str = Card::LightningBolt;
    const SHRIEKER: &str = Card::Fireshrieker;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("three Pirates that dealt combat damage let Admiral Beckett Brass steal")
            .interaction(&[PIRATES])
            .battlefield(P0, &[BRASS, PIRATES, PIRATES])
            .battlefield(P1, &[Prop::Artifact, Card::Forest])
            .actions(&[
                ME.pt(PIRATES, 2, 2),
                ME.pt(BRASS, 3, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRASS),
                ME.attacks_with(PIRATES),
                ME.attacks_with(PIRATES),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(Prop::Artifact, 1),
                THEM.controls(Card::Forest, 1),
            ]),
        Scenario::new("the Admiral counts a dead Pirate that hit before the Admiral was there")
            .interaction(&[PIRATES, BOLT])
            .battlefield(
                P0,
                &[
                    PIRATES,
                    PIRATES,
                    PIRATES,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[BRASS, BOLT])
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PIRATES),
                ME.attacks_with(PIRATES),
                ME.attacks_with(PIRATES),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                ME.casts(BOLT),
                ME.targets(PIRATES),
                Resolve,
                ME.controls(PIRATES, 2),
                ME.casts(BRASS),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(Prop::Artifact, 1),
            ]),
        // Three times combat damage was dealt, by two Pirates.
        Scenario::new("a Pirate with double strike is one Pirate for the Admiral")
            .interaction(&[PIRATES, SHRIEKER])
            .battlefield(
                P0,
                &[BRASS, PIRATES, SHRIEKER, Card::Mountain, Card::Mountain],
            )
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                ME.activates(SHRIEKER, 1),
                ME.targets(PIRATES),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRASS),
                ME.attacks_with(PIRATES),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
                advance_to(1, TurnStep::End),
                stack(0),
                THEM.controls(Prop::Artifact, 1),
            ]),
    ];
}
