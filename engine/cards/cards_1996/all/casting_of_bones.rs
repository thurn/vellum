// Generated from the card store by `just card header`: notes go below the end marker.
//! Casting of Bones {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, draw three cards, then discard one of them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastingOfBones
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
            draw(you(), 3),
            choose_cards_among(you(), those(), 1),
            discard_cards(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The Forest already in hand is not among the three drawn, so it stays.
        Scenario::new("Casting of Bones: draw three and discard one of those")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Prop::Vanilla,
                ],
            )
            .hand(
                P0,
                &[Card::CastingOfBones, Card::LightningBolt, Card::Forest],
            )
            .library(P0, &[Card::Island, Card::Plains, Card::Swamp])
            .actions(&[
                ME.casts(Card::CastingOfBones),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.picks(Card::Island),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has_cards(Zone::Hand, 3),
            ]),
    ];
}
