// Generated from the card store by `just card header`: notes go below the end marker.
//! Codecracker Hound {2}{U}
//! Creature — Dog, 2/1
//!
//! When this creature enters, look at the top two cards of your library. Put one into your hand and
//! the other into your graveyard.
//! Warp {2}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CodecrackerHound
    .abilities(&[when_enters(&dig_choose(
        you(),
        2,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        },
        LibraryRest::Graveyard,
    ))])
    .casting(&[CastingOption::warp(mana("{2}{U}"))])
    .card();
