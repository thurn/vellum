// Generated from the card store by `just card header`: notes go below the end marker.
//! Michelangelo, Game Master {2}{G}
//! Legendary Creature — Mutant Ninja Turtle, 3/3
//!
//! Disappear — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, put a +1/+1 counter on Michelangelo.
// End of the generated card header.
// Provisional (unread 6281e7f6d5cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MichelangeloGameMaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Disappear")])
    .card();
