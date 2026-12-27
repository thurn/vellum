// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia, Mobilized for War {1}{B}{R}
//! Legendary Creature — Vampire Knight, 3/3
//!
//! Flying
//! Whenever another creature you control enters, you may discard a card. If you do, put a +1/+1
//! counter on that creature, it gains haste until end of turn, and it becomes a Vampire in addition
//! to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OliviaMobilizedForWar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&ANOTHER_CREATURE_ENTERS).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(
                Condition::Did,
                &sequence(&[
                    add_counters(that_card(), CounterKind::PlusOne, 1),
                    modify(
                        that_card(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                    modify(
                        that_card(),
                        &[Modification::AddSubtype(Subtype::Vampire)],
                        Duration::Indefinite,
                    ),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And, Join::And])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OLIVIA: &str = Card::OliviaMobilizedForWar;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Olivia's discard gives the creature a counter, haste and the Vampire type")
            .hand(P0, &[BEARS, Card::Island])
            .battlefield(P0, &[OLIVIA, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.pt(BEARS, 3, 3),
                ME.has_subtype(BEARS, Subtype::Vampire, true),
                ME.has_subtype(BEARS, Subtype::Bear, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(BEARS, 3, 3),
                ME.has_subtype(BEARS, Subtype::Vampire, true),
            ]),
        Scenario::new("Olivia does nothing for an opponent's creature")
            .at(1, P1, TurnStep::PrecombatMain)
            .hand(P0, &[Card::Island])
            .battlefield(P0, &[OLIVIA])
            .hand(P1, &[BEARS])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                THEM.casts(BEARS),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Hand, 1),
                THEM.pt(BEARS, 2, 2),
            ]),
    ];
}
