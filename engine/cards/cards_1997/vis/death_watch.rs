// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Watch {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, its controller loses life equal to its power and you gain life
//! equal to its toughness.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathWatch
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            Effect::LoseLife {
                player: controller_of(that_card()),
                amount: Amount::Power(Objects::TriggeredOn),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::TriggeredOn),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature's controller, not the Aura's.
        Scenario::new("an opponent whose enchanted creature dies loses the life")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::DeathWatch, Card::LightningBolt])
            .battlefield(P0, &[Card::Swamp, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::DeathWatch),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.life(18),
                ME.life(21),
            ]),
    ];
}
