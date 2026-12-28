// Generated from the card store by `just card header`: notes go below the end marker.
//! Meddle {1}{U}
//! Instant
//!
//! If target spell has only one target and that target is a creature, change that spell's target to
//! another creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Meddle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeSingleTargetToAnotherCreature {
                must_target_this: false,
            },
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Meddle moves a creature spell's only target to another creature")
                .interaction(&[Card::LightningBolt, Card::LlanowarElves])
                .hand(P0, &[Card::Meddle])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::GrizzlyBears,
                        Card::LlanowarElves,
                    ],
                )
                .hand(P1, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Mountain])
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.targets(Card::GrizzlyBears),
                    ME.casts(Card::Meddle),
                    Resolve,
                    Resolve,
                    ME.controls(Card::GrizzlyBears, 1),
                    ME.has(Zone::Graveyard, Card::LlanowarElves, 1),
                ]),
        ];
}
