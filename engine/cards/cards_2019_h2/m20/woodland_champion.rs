// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Champion {1}{G}
//! Creature — Elf Scout, 2/2
//!
//! Whenever one or more tokens you control enter, put that many +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::WoodlandChampion
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
        )
        .batched(),
    )
    .effect(&Effect::AddCounters {
        objects: Objects::This,
        kind: CounterKind::PlusOne,
        count: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMPION: &str = Card::WoodlandChampion;
    const FODDER: &str = Card::DragonFodder;
    const GOBLIN: &str = "Goblin Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Woodland Champion counts both Goblins even after one dies")
                .interaction(&[FODDER, Card::Shock])
                .battlefield(
                    P0,
                    &[CHAMPION, Card::Mountain, Card::Mountain, Card::Mountain],
                )
                .hand(P0, &[FODDER, Card::Shock])
                .actions(&[
                    ME.casts(FODDER),
                    Resolve,
                    ME.controls(GOBLIN, 2),
                    ME.casts(Card::Shock),
                    ME.targets(GOBLIN),
                    Resolve,
                    ME.controls(GOBLIN, 1),
                    Resolve,
                    ME.pt(CHAMPION, 4, 4),
                ]),
        ];
}
