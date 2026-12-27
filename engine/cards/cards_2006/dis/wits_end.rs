// Generated from the card store by `just card header`: notes go below the end marker.
//! Wit's End {5}{B}{B}
//! Sorcery
//!
//! Target player discards their hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitsEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard_cards(hand_of(&target_player())))])
    .card();
