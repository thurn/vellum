// Generated from the card store by `just card header`: notes go below the end marker.
//! Banewasp Affliction {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, that creature's controller loses life equal to its toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanewaspAffliction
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
        .effect(&Effect::LoseLife {
            player: controller_of(that_card()),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature's controller, not the Aura's.
        Scenario::new("an opponent whose enchanted creature dies loses the life")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::BanewaspAffliction, Card::LightningBolt])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::BanewaspAffliction),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.life(20),
            ]),
    ];
}
