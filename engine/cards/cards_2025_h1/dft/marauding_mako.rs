// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Mako {R}
//! Creature — Shark Pirate, 1/1
//!
//! Whenever you discard one or more cards, put that many +1/+1 counters on this creature.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingMako
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched()).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAKO: &str = Card::MaraudingMako;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Thoughtseize targeting yourself gives one counter, and cleanup discards give two in one trigger",
        )
        .interaction(&[Card::Thoughtseize])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MAKO, Card::Swamp])
        .hand(
            P0,
            &[
                Card::Thoughtseize,
                Prop::Vanilla,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .library(P1, &[Card::Plains])
        .actions(&[
            ME.casts(Card::Thoughtseize),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.pt(MAKO, 2, 2),
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Hand, 7),
            ME.pt(MAKO, 4, 4),
        ]),
    ];
}
