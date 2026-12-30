// Generated from the card store by `just card header`: notes go below the end marker.
//! Furious Spinesplitter {2}{R/G}{R/G}
//! Creature — Ogre Warrior, 3/3
//!
//! Trample
//! At the beginning of your end step, put a +1/+1 counter on this creature for each opponent who
//! was dealt damage this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuriousSpinesplitter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::PlayersWho(
                    Players::EachOpponent,
                    &Condition::Compare(
                        Amount::Tally(Players::You, Tally::DealtDamage, Span::ThisTurn),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                ),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
