// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatic of the Harrowing {3}{B}
//! Creature — Human Cleric, 2/2
//!
//! When this creature enters, each player discards a card. If you discarded a card this way, draw a
//! card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The card you discarded this way, and no other player's.
const DISCARDED_BY_YOU: Objects = matching(&Objects::Those, Filter::Owned(&Players::You));

pub static CARD: CardDef = Printed::FanaticOfTheHarrowing
    .abilities(&[when_enters(&sequence(&[
        discard(each_player(), 1),
        if_then(exists(&DISCARDED_BY_YOU), &draw(you(), 1)),
    ]))])
    .card();
