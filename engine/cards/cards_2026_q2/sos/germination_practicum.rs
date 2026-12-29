// Generated from the card store by `just card header`: notes go below the end marker.
//! Germination Practicum {3}{G}{G}
//! Sorcery — Lesson
//!
//! Put two +1/+1 counters on each creature you control.
//! Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a
//! copy of it from exile without paying its mana cost at the beginning of each of your first main
//! phases.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GerminationPracticum
    .abilities(&[
        Ability::spell().effect(&add_counters(
            permanents(creature_you_control()),
            CounterKind::PlusOne,
            2,
        )),
        Ability::paradigm(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRACTICUM: &str = Card::GerminationPracticum;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Germination Practicum counts your creatures as it and its copy resolve")
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Prop::Vanilla,
                    ],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .hand(P0, &[PRACTICUM, Prop::FlashCreature])
                .library(P0, &[Card::Forest; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.casts(PRACTICUM),
                    ME.casts(Prop::FlashCreature),
                    Resolve,
                    Resolve,
                    ME.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
                    ME.counters(Prop::FlashCreature, CounterKind::PlusOne, 2),
                    THEM.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.passes(),
                    THEM.done_attacking(),
                    advance_to(3, TurnStep::PrecombatMain),
                    Resolve,
                    ME.chooses(DecisionKind::CastOffer, PRACTICUM),
                    Resolve,
                    ME.counters(Prop::Vanilla, CounterKind::PlusOne, 4),
                    ME.counters(Prop::FlashCreature, CounterKind::PlusOne, 4),
                    THEM.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                ]),
        ];
}
