// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast on the Fallen {2}{B}
//! Enchantment
//!
//! At the beginning of each upkeep, if an opponent lost life last turn, put a +1/+1 counter on
//! target creature you control.
// End of the generated card header.
// Provisional (unread 776b371b367f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeastOnTheFallen
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::LastTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
