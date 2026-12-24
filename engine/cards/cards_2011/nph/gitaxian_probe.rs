// Generated from the card store by `just card header`: notes go below the end marker.
//! Gitaxian Probe {U/P}
//! Sorcery
//!
//! ({U/P} can be paid with either {U} or 2 life.)
//! Look at target player's hand.
//! Draw a card.
// End of the generated card header.
// Phase draft c50ddf30707f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GitaxianProbe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            draw(you(), 1),
        ]))])
    .card();
