// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani's Presence {G}
//! Enchantment
//!
//! Whenever a spell you've cast is countered, draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultanisPresence
    .abilities(&[
        Ability::triggered(&Trigger::has_cast_spell_countered(Players::You))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRESENCE: &str = Card::MultanisPresence;
    const COUNTER: &str = Card::Counterspell;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Multani's Presence draws as an opponent counters your spell")
            .battlefield(P0, &[PRESENCE, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla])
            .library(P0, &[Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[COUNTER])
            .actions(&[
                ME.casts(Prop::Vanilla),
                ME.passes(),
                THEM.casts(COUNTER),
                THEM.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        // It doesn't matter who controls what counters the spell.
        Scenario::new("Multani's Presence draws as you counter your own spell")
            .battlefield(
                P0,
                &[PRESENCE, Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Prop::Vanilla, COUNTER])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(Prop::Vanilla),
                ME.casts(COUNTER),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        // A spell whose targets are all illegal isn't countered (see CR 608.2b).
        Scenario::new("Multani's Presence ignores a spell that fizzles")
            .battlefield(
                P0,
                &[
                    PRESENCE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::Removal, Prop::Removal])
            .library(P0, &[Card::Forest])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Prop::Removal),
                ME.targets(Prop::GreenCreature),
                ME.casts(Prop::Removal),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 0),
            ]),
    ];
}
