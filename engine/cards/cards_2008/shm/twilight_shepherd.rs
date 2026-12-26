// Generated from the card store by `just card header`: notes go below the end marker.
//! Twilight Shepherd {3}{W}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying, vigilance
//! When this creature enters, return to your hand all cards in your graveyard that were put there
//! from the battlefield this turn.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 4aaaf56d3fde, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwilightShepherd
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        when_enters(&return_to_hand(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ))),
        Ability::persist(),
    ])
    .card();
