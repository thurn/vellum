// Generated from the card store by `just card header`: notes go below the end marker.
//! Fate Foretold {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! When enchanted creature dies, its controller draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateForetold
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&draw(controller_of(that_card()), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature's controller, not the Aura's.
        Scenario::new("an opponent whose enchanted creature dies draws the card")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::FateForetold, Card::LightningBolt])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(Card::FateForetold),
                Resolve,
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
