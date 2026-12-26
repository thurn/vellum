// Generated from the card store by `just card header`: notes go below the end marker.
//! Moldgraf Millipede {4}{G}
//! Creature — Insect Horror, 2/2
//!
//! When this creature enters, mill three cards, then put a +1/+1 counter on this creature for each
//! creature card in your graveyard. (To mill three cards, put the top three cards of your library
//! into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoldgrafMillipede
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 3),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
