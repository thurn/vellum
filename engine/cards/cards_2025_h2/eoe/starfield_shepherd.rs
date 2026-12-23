// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfield Shepherd {3}{W}{W}
//! Creature — Angel, 3/2
//!
//! Flying
//! When this creature enters, search your library for a basic Plains card or a creature card with
//! mana value 1 or less, reveal it, put it into your hand, then shuffle.
//! Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_PLAINS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Plains),
    Filter::Supertypes(Supertypes::BASIC),
]);
const SMALL_CREATURE: Filter = Filter::All(&[creature(), mana_value_at_most(1)]);

pub static CARD: CardDef = Printed::StarfieldShepherd
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&search(
        you(),
        Filter::AnyOf(&[BASIC_PLAINS, SMALL_CREATURE]),
        Found::RevealToHand,
    ))])
    .casting(&[CastingOption::Warp(mana("{1}{W}"))])
    .card();
