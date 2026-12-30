// Generated from the card store by `just card header`: notes go below the end marker.
//! Wu Spy {1}{U}
//! Creature — Human Soldier Rogue, 1/1
//!
//! When this creature enters, look at the top two cards of target player's library. Put one of them
//! into their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The two cards looked at.
const TOP_TWO: Objects = top_of_library(&target_player(), 2);

pub static CARD: CardDef = Printed::WuSpy
    .abilities(&[when_enters(&sequence(&[
        look_at(you(), TOP_TWO),
        choose_cards_among(you(), TOP_TWO, 1),
        put_into_graveyard(those()),
    ]))
    .target(&TargetSpec::player())])
    .card();
