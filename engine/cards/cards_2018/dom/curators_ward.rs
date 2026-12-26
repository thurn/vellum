// Generated from the card store by `just card header`: notes go below the end marker.
//! Curator's Ward {2}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! Enchanted permanent has hexproof.
//! When enchanted permanent leaves the battlefield, if it was historic, draw two cards. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuratorsWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Leaves, vellum_card::Subject::AttachedTo) },
        )
        .only_if(&Condition::Is(Objects::TriggeredOn, Filter::Historic))
        .effect(&draw(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WARD: &str = Card::CuratorsWard;
    const SWORD: &str = Card::ShortSword;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Curator's Ward draws two when Shatter destroys the enchanted artifact")
            .interaction(&[SWORD, Card::Shatter])
            .battlefield(
                P0,
                &[
                    SWORD,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[WARD, Card::Shatter])
            .library(P0, &[Card::Plains; 4])
            .actions(&[
                ME.casts(WARD),
                ME.targets(SWORD),
                Resolve,
                ME.casts(Card::Shatter),
                Resolve,
                ME.has(Zone::Graveyard, SWORD, 1),
                ME.has_cards(Zone::Hand, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 2),
            ]),
        Scenario::new("Curator's Ward does not trigger when an ordinary creature dies")
            .interaction(&[Card::LightningStrike])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[WARD, Card::LightningStrike])
            .actions(&[
                ME.casts(WARD),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.casts(Card::LightningStrike),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                stack(0),
            ]),
        Scenario::new(
            "The controller of Curator's Ward draws when the opponent destroys their own artifact",
        )
        .interaction(&[SWORD, Card::Shatter])
        .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
        .battlefield(P1, &[SWORD, Card::Mountain, Card::Mountain])
        .hand(P0, &[WARD])
        .hand(P1, &[Card::Shatter])
        .library(P0, &[Card::Plains; 4])
        .actions(&[
            ME.casts(WARD),
            ME.targets(SWORD),
            Resolve,
            ME.passes(),
            THEM.casts(Card::Shatter),
            Resolve,
            THEM.has(Zone::Graveyard, SWORD, 1),
            ME.has(Zone::Hand, Card::Plains, 2),
            THEM.has_cards(Zone::Hand, 0),
        ]),
        Scenario::new("Curator's Ward draws two when a Saga returns to hand")
            .interaction(&[Card::HistoryOfBenalia, Card::Boomerang])
            .battlefield(
                P0,
                &[
                    Card::HistoryOfBenalia,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[WARD, Card::Boomerang])
            .library(P0, &[Card::Plains; 4])
            .actions(&[
                ME.casts(WARD),
                ME.targets(Card::HistoryOfBenalia),
                Resolve,
                ME.casts(Card::Boomerang),
                ME.targets(Card::HistoryOfBenalia),
                Resolve,
                ME.has(Zone::Hand, Card::HistoryOfBenalia, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 2),
            ]),
    ];
}
