// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar, Moonlit Sovereign {3}{G}{G}
//! Legendary Creature — Werewolf Noble, 4/4
//!
//! Flash
//! At the beginning of your end step, if you didn't cast a spell this turn, put two +1/+1 counters
//! on Edgar.
//! {4}{G}: Put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread cf2673b29eca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdgarMoonlitSovereign
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
        Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
