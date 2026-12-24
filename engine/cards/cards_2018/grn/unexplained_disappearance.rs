// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexplained Disappearance {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
//! Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// End of the generated card header.
// Provisional (unread 1a68ccc544c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexplainedDisappearance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), surveil(you(), 1)]))])
    .card();
