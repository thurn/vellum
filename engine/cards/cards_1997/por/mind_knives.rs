// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Knives {1}{B}
//! Sorcery
//!
//! Target opponent discards a card at random.
// End of the generated card header.
// Provisional (unread 829107c807dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindKnives
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
