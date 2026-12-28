// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceti Eel {3}{B}
//! Creature — Worm, 2/2
//!
//! When this creature enters, mill two cards, then put a +1/+1 counter on this creature for each
//! artifact and/or creature card in your graveyard. (To mill two cards, put the top two cards of
//! your library into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CetiEel
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 2),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            )),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
