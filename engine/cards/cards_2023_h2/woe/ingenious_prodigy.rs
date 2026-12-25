// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Prodigy {X}{U}
//! Creature — Human Wizard, 0/1
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! This creature enters with X +1/+1 counters on it.
//! At the beginning of your upkeep, if this creature has one or more +1/+1 counters on it, you may
//! remove a +1/+1 counter from it. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IngeniousProdigy
    .keywords(Keywords::SKULK)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Is(this(), with_counter(CounterKind::PlusOne)))
            .effect(&sequence(&[
                may(you(), &remove_counters(this(), CounterKind::PlusOne, 1)),
                if_then(if_you_do(), &draw(you(), 1)),
            ])),
    ])
    .card();
