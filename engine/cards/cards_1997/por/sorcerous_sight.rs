// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerous Sight {U}
//! Sorcery
//!
//! Look at target opponent's hand.
//! Draw a card.
// End of the generated card header.
// Phase draft 90efc4c00173: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorcerousSight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            draw(you(), 1),
        ]))])
    .card();
