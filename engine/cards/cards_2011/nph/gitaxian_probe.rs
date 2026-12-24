// Generated from the card store by `just card header`: notes go below the end marker.
//! Gitaxian Probe {U/P}
//! Sorcery
//!
//! ({U/P} can be paid with either {U} or 2 life.)
//! Look at target player's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread c50ddf30707f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GitaxianProbe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            draw(you(), 1),
        ]))])
    .card();
