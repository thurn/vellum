// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromkirk Bloodthief {2}{B}
//! Creature — Vampire Rogue, 2/2
//!
//! At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on
//! target Vampire you control.
// End of the generated card header.
// Provisional (unread 7d74df41c774, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromkirkBloodthief
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
