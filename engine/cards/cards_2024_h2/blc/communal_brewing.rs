// Generated from the card store by `just card header`: notes go below the end marker.
//! Communal Brewing {2}{G}
//! Enchantment
//!
//! When this enchantment enters, any number of target opponents each draw a card. Put an ingredient
//! counter on this enchantment, then put an ingredient counter on it for each card drawn this way.
//! Whenever you cast a creature spell, that creature enters with X additional +1/+1 counters on it,
//! where X is the number of ingredient counters on this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommunalBrewing
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Player,
                Filter::Whose(&Players::EachOpponent),
            ))
            .effect(&sequence(&[
                draw(target_player(), 1),
                with_saved_count(
                    &Amount::ThatMany,
                    &sequence(&[
                        add_counters(this(), CounterKind::Ingredient, 1),
                        Effect::AddCounters {
                            objects: this(),
                            kind: CounterKind::Ingredient,
                            count: Amount::Carried,
                        },
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::casts(Players::You, creature())).effect(
            &enters_with_additional(
                Objects::TriggeredOn,
                CounterKind::PlusOne,
                Amount::Counters(Objects::This, CounterKind::Ingredient),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Quantum Riddler's replacement has the opponent draw two cards, and both count.
        Scenario::new("Communal Brewing counts both cards of a draw Quantum Riddler increases")
            .interaction(&[Card::QuantumRiddler])
            .hand(P0, &[Card::CommunalBrewing])
            .battlefield(P0, &[Card::Forest; 3])
            .battlefield(P1, &[Card::QuantumRiddler])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::CommunalBrewing),
                Resolve,
                ME.target_count(1),
                Resolve,
                THEM.has_cards(Zone::Hand, 2),
                ME.counters(Card::CommunalBrewing, CounterKind::Ingredient, 3),
            ]),
        Scenario::new("A creature cast enters with a +1/+1 counter for each ingredient counter")
            .hand(P0, &[Card::CommunalBrewing, Card::GrizzlyBears])
            .battlefield(P0, &[Card::Forest; 5])
            .actions(&[
                ME.casts(Card::CommunalBrewing),
                Resolve,
                ME.target_count(0),
                Resolve,
                ME.counters(Card::CommunalBrewing, CounterKind::Ingredient, 1),
                ME.casts(Card::GrizzlyBears),
                Resolve,
                Resolve,
                ME.counters(Card::GrizzlyBears, CounterKind::PlusOne, 1),
                ME.counters(Card::CommunalBrewing, CounterKind::Ingredient, 1),
            ]),
    ];
}
