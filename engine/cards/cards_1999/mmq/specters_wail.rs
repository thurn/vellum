// Generated from the card store by `just card header`: notes go below the end marker.
//! Specter's Wail {1}{B}
//! Sorcery
//!
//! Target player discards a card at random.
// End of the generated card header.
// Provisional (unread eec0d8d3c0eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectersWail
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
