// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenuous Truce {1}{W}
//! Enchantment — Aura
//!
//! Enchant opponent
//! At the beginning of enchanted opponent's end step, you and that player each draw a card.
//! When you attack enchanted opponent or a planeswalker they control or when they attack you or a
//! planeswalker you control, sacrifice this Aura.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenuousTruce
    .abilities(&[
        Ability::spell().target(&TargetSpec::opponent()),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::Enchanted))
            // The player whose turn it is draws first (see CR 121.2c).
            .effect(&sequence(&[draw(that_player(), 1), draw(you(), 1)])),
        Ability::triggered(&Trigger::you_and_enchanted_attack()).effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRUCE: &str = Card::TenuousTruce;

    const CAST: Scenario = Scenario::setup()
        .hand(P0, &[TRUCE])
        .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Vanilla])
        .battlefield(P1, &[Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("attacking the enchanted opponent sacrifices the Aura")
            .actions(&[
                ME.casts(TRUCE),
                Resolve,
                ME.controls(TRUCE, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, TRUCE, 1),
            ]),
        CAST.titled("the enchanted opponent's attack on you sacrifices the Aura")
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(TRUCE),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                ME.controls(TRUCE, 1),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, TRUCE, 1),
            ]),
    ];
}
