// Generated from the card store by `just card header`: notes go below the end marker.
//! Aligned Hedron Network {4}
//! Artifact
//!
//! When this artifact enters, exile all creatures with power 5 or greater until this artifact
//! leaves the battlefield. (Those creatures return under their owners' control.)
// End of the generated card header.
// Provisional (unread 70332c540aaf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlignedHedronNetwork
    .abilities(&[when_enters(&exile_until_this_leaves(permanents(
        Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
    )))])
    .card();
