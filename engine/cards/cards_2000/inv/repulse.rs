// Generated from the card store by `just card header`: notes go below the end marker.
//! Repulse {2}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Phase draft ed580efae182: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Repulse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
