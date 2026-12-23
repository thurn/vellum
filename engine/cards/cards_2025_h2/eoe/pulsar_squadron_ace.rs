// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulsar Squadron Ace {1}{W}
//! Creature — Human Pilot, 1/2
//!
//! When this creature enters, look at the top five cards of your library. You may reveal a
//! Spacecraft card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order. If you didn't put a card into your hand this way, put a +1/+1 counter
//! on this creature.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOK_FOR_A_SPACECRAFT: Effect = sequence(&[
    dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Spacecraft))),
        LibraryOrder::Random,
    ),
    if_then(
        Condition::Not(&Condition::Did),
        &add_counters(this(), CounterKind::PlusOne, 1),
    ),
]);

pub static CARD: CardDef = Printed::PulsarSquadronAce
    .abilities(&[when_enters(&LOOK_FOR_A_SPACECRAFT)])
    .card();
