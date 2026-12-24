// Generated from the card store by `just card header`: notes go below the end marker.
//! Consulate Crackdown {3}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, exile all artifacts your opponents control until this enchantment
//! leaves the battlefield.
// End of the generated card header.
// Provisional (unread 58223670151d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsulateCrackdown
    .abilities(&[when_enters(&exile_until_this_leaves(permanents(
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::EachOpponent),
        ]),
    )))])
    .card();
