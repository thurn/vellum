// Generated from the card store by `just card header`: notes go below the end marker.
//! Pests of Honor {2}{W}
//! Creature — Mouse, 2/2
//!
//! Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered
//! the battlefield under your control this turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread da76ee48f429, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestsOfHonor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();
