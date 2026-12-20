// Generated from the card store by `just card header`: notes go below the end marker.
//! Drag Under {2}{U}
//! Sorcery
//!
//! Return target creature to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Phase draft 460ea6f438a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragUnder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
