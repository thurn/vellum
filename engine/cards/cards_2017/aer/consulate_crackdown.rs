// Generated from the card store by `just card header`: notes go below the end marker.
//! Consulate Crackdown {3}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, exile all artifacts your opponents control until this enchantment
//! leaves the battlefield.
// End of the generated card header.
// Phase draft 58223670151d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsulateCrackdown
    .abilities(&[when_enters(&exile_until_this_leaves(permanents(
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::EachOpponent),
        ]),
    )))])
    .card();
