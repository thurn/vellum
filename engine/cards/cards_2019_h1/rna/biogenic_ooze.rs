// Generated from the card store by `just card header`: notes go below the end marker.
//! Biogenic Ooze {3}{G}{G}
//! Creature — Ooze, 2/2
//!
//! When this creature enters, create a 2/2 green Ooze creature token.
//! At the beginning of your end step, put a +1/+1 counter on each Ooze you control.
//! {1}{G}{G}{G}: Create a 2/2 green Ooze creature token.
// End of the generated card header.
// Phase draft 0ecf9646d8ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Biogenic Ooze
static OOZE: CardDef = Token::OozeToken.card();

pub static CARD: CardDef = Printed::BiogenicOoze
    .abilities(&[
        when_enters(&create_tokens(you(), &OOZE, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Ooze),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{1}{G}{G}{G}"))).effect(&create_tokens(
            you(),
            &OOZE,
            1,
        )),
    ])
    .card()
    .creating(&[&OOZE]);
