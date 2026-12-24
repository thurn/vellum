// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Corrosion {2}{U}
//! Enchantment
//!
//! Whenever you draw a card, each opponent mills two cards.
// End of the generated card header.
// Provisional (unread 765bdd59839c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicCorrosion
    .abilities(
        &[Ability::triggered(&const { Trigger::draws(Players::You) })
            .effect(&mill(each_opponent(), 2))],
    )
    .card();
