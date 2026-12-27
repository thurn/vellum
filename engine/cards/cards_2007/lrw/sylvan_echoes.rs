// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Echoes {G}
//! Enchantment
//!
//! Whenever you clash and win, you may draw a card. (This ability triggers after the clash ends.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanEchoes
    .abilities(&[
        Ability::triggered(&Trigger::wins_clash(Players::You)).effect(&may(you(), &draw(you(), 1)))
    ])
    .card();
