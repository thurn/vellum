// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield-Wall Sentinel {4}
//! Artifact Creature — Golem, 1/3
//!
//! Defender
//! When this creature enters, you may search your library for a creature card with defender, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread e49183e7f348, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldWallSentinel
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEFENDER),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
