// Generated from the card store by `just card header`: notes go below the end marker.
//! Messenger Jays {4}{U}
//! Creature — Bird, 2/1
//!
//! Flying
//! Council's dilemma — When this creature enters, starting with you, each player votes for feather
//! or quill. Put a +1/+1 counter on this creature for each feather vote and draw a card for each
//! quill vote. For each card drawn this way, discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MessengerJays
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::vote(
        &["feather", "quill"],
        &sequence(&[
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Votes(0),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Votes(1),
            },
            Effect::Discard {
                player: you(),
                count: Amount::ThatMany,
            },
        ]),
    ))])
    .card();
