// Generated from the card store by `just card header`: notes go below the end marker.
//! Zopandrel, Hunger Dominus {5}{G}{G}
//! Legendary Creature — Phyrexian Horror, 4/6
//!
//! Reach
//! At the beginning of each combat, double the power and toughness of each creature you control
//! until end of turn.
//! {G/P}{G/P}, Sacrifice two other creatures: Put an indestructible counter on Zopandrel. ({G/P}
//! can be paid with either {G} or 2 life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ZopandrelHungerDominus
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{G/P}{G/P}"),
            &[CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    other: true,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .effect(&add_counters(this(), CounterKind::Indestructible, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
