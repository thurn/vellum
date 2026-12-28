// Generated from the card store by `just card header`: notes go below the end marker.
//! Gowron, Eager for Battle {2}{B}{R}
//! Legendary Creature — Klingon Warrior, 3/3
//!
//! Whenever another creature dies, put a +1/+1 counter on Gowron.
//! Sacrifice another creature: Gowron gains trample until end of turn. If you sacrificed a Klingon
//! this way, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::GowronEagerForBattle
    .abilities(&[
        Ability::triggered(&ANOTHER_DIES).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{0}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Sacrifice),
                    Filter::Subtype(Subtype::Klingon),
                ),
                &sequence(&[draw(you(), 1), lose_life(you(), 1)]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GOWRON: &str = Card::GowronEagerForBattle;
    // Changeling makes it every creature type, so it is a Klingon.
    const KLINGON: &str = Card::UniversalAutomaton;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sacrificing a Klingon draws a card and costs 1 life")
                .interaction(&[KLINGON])
                .battlefield(P0, &[GOWRON, KLINGON])
                .library(P0, &[Card::Swamp, Card::Swamp])
                .actions(&[
                    ME.activates(GOWRON, 1),
                    Resolve,
                    Resolve,
                    ME.counters(GOWRON, CounterKind::PlusOne, 1),
                    ME.has_cards(Zone::Hand, 1),
                    ME.life(19),
                ]),
        ];
}
