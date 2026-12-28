// Generated from the card store by `just card header`: notes go below the end marker.
//! Loki, God of Mischief {1}{U}
//! Legendary Creature — God Sorcerer Villain, 2/1
//!
//! Whenever a player or permanent becomes the target of an ability you control, draw a card. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LokiGodOfMischief
    .abilities(&[
        Ability::triggered(&Trigger::PLAYER_OR_PERMANENT_TARGETED_BY_YOUR_ABILITY)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOKI: &str = Card::LokiGodOfMischief;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an ability that targets a player draws one card, only once each turn")
            .interaction(&[Card::ProdigalSorcerer])
            .battlefield(P0, &[LOKI, Card::ProdigalSorcerer, Card::ProdigalSorcerer])
            .library(P0, &[Card::Forest; 3])
            .actions(&[
                ME.activates(Card::ProdigalSorcerer, 0),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                Resolve,
                ME.activates(Card::ProdigalSorcerer, 0),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                THEM.life(18),
            ]),
        Scenario::new("an ability that targets a permanent draws a card and a spell does not")
            .interaction(&[Card::ProdigalSorcerer, Card::LightningBolt])
            .battlefield(P0, &[LOKI, Card::ProdigalSorcerer, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Forest; 3])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.activates(Card::ProdigalSorcerer, 0),
                ME.targets(Prop::Vanilla),
                stack(2),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
