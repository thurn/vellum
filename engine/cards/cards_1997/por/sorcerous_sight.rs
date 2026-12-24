// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerous Sight {U}
//! Sorcery
//!
//! Look at target opponent's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 90efc4c00173, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorcerousSight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            draw(you(), 1),
        ]))])
    .card();
