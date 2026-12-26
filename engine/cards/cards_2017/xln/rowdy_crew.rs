// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowdy Crew {2}{R}{R}
//! Creature — Human Pirate, 3/3
//!
//! Trample
//! When this creature enters, draw three cards, then discard two cards at random. If two cards that
//! share a card type are discarded this way, put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RowdyCrew
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 3),
        discard_at_random(you(), Amount::Fixed(2)),
        if_then(
            Condition::ShareCardType(Objects::Those),
            &add_counters(this(), CounterKind::PlusOne, 2),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .card();
