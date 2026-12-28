// Generated from the card store by `just card header`: notes go below the end marker.
//! Pious Kitsune {2}{W}
//! Creature — Fox Cleric, 1/2
//!
//! At the beginning of your upkeep, put a devotion counter on this creature. Then if a creature
//! named Eight-and-a-Half-Tails is on the battlefield, you gain 1 life for each devotion counter on
//! this creature.
//! {T}, Remove a devotion counter from this creature: You gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiousKitsune
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Devotion, 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Eight-and-a-Half-Tails"),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Counters(Objects::This, CounterKind::Devotion),
                },
            ),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Devotion),
        ]))
        .effect(&gain_life(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
