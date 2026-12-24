// Generated from the card store by `just card header`: notes go below the end marker.
//! Compy Swarm {1}{B}{G}
//! Creature — Dinosaur, 2/2
//!
//! At the beginning of your end step, if a creature died this turn, create a tapped token that's a
//! copy of this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompySwarm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_copies_arriving(
                you(),
                this(),
                Amount::Fixed(1),
                None,
                &Arrival::TAPPED,
            )),
    ])
    .card();
