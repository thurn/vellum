// Generated from the card store by `just card header`: notes go below the end marker.
//! Needletooth Pack {3}{G}{G}
//! Creature — Dinosaur, 4/5
//!
//! Morbid — At the beginning of your end step, if a creature died this turn, put two +1/+1 counters
//! on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedletoothPack
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();

