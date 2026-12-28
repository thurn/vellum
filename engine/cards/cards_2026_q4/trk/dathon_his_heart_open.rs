// Generated from the card store by `just card header`: notes go below the end marker.
//! Dathon, His Heart Open {G}{U}{R}
//! Legendary Creature — Tamarian Officer, 3/3
//!
//! Whenever you cast an enchantment spell, draw a card. If it's a Saga spell, Dathon deals 2 damage
//! to each opponent.
//! {2}: Choose a counter on target enchantment you control. Put another counter of that kind on it.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DathonHisHeartOpen
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Saga)),
                &deal_damage_to(each_opponent(), 2),
            ),
        ])),
        Ability::activated(Cost::mana(mana("{2}")))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                yours(),
            ])))
            .effect(&duplicate_counter_kind(Recipients::Permanents(target()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DATHON: &str = Card::DathonHisHeartOpen;
    const SAGA: &str = Card::TheInnerLight;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Saga spell draws a card and Dathon damages each opponent")
                .interaction(&[SAGA])
                .battlefield(
                    P0,
                    &[
                        DATHON,
                        Card::Forest,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[SAGA])
                .library(P0, &[Card::Plains, Card::Plains])
                .actions(&[
                    ME.casts(SAGA),
                    Resolve,
                    THEM.life(18),
                    ME.has_cards(Zone::Hand, 1),
                    Resolve,
                    ME.activates(DATHON, 1),
                    Resolve,
                    ME.counters(SAGA, CounterKind::Lore, 2),
                ]),
        ];
}
