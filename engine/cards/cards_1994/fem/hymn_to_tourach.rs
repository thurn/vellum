// Generated from the card store by `just card header`: notes go below the end marker.
//! Hymn to Tourach {B}{B}
//! Sorcery
//!
//! Target player discards two cards at random.
// End of the generated card header.
// Provisional (unread 3ec431b43a47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HymnToTourach
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::Fixed(2)))])
    .card();
