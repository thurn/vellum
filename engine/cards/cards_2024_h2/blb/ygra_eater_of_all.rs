// Generated from the card store by `just card header`: notes go below the end marker.
//! Ygra, Eater of All {3}{B}{G}
//! Legendary Creature — Elemental Cat, 6/6
//!
//! Ward—Sacrifice a Food.
//! Other creatures are Food artifacts in addition to their other types and have "{2}, {T},
//! Sacrifice this permanent: You gain 3 life."
//! Whenever a Food is put into a graveyard from the battlefield, put two +1/+1 counters on Ygra.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::YgraEaterOfAll
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Food,
        ))])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature())),
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::ARTIFACT),
                Modification::AddSubtype(Subtype::Food),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::Subtype(Subtype::Food)),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YGRA: &str = Card::YgraEaterOfAll;
    const EGG: &str = Card::GoldenEgg;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a noncreature Food put into a graveyard gives Ygra two counters")
            .interaction(&[EGG])
            .battlefield(P0, &[YGRA, EGG, Card::Forest, Card::Forest])
            .library(P0, &[Card::Forest])
            .library(P1, &[Card::Forest])
            .actions(&[
                // The Egg's third ability sacrifices it to gain 3 life.
                ME.activates(EGG, 2),
                Resolve,
                ME.counters(YGRA, CounterKind::PlusOne, 2),
                Resolve,
                ME.life(23),
            ]),
        Scenario::new("a creature that dies together with Ygra was still a Food")
            .interaction(&[Card::DayOfJudgment])
            .hand(P0, &[Card::DayOfJudgment])
            .battlefield(
                P0,
                &[YGRA, Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Forest])
            .library(P1, &[Card::Forest])
            .actions(&[
                ME.casts(Card::DayOfJudgment),
                Resolve,
                ME.has(Zone::Graveyard, YGRA, 1),
                // Ygra's ability triggered for the other creature, though Ygra has left.
                stack(1),
                Resolve,
                stack(0),
            ]),
    ];
}
