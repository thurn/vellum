// Generated from the card store by `just card header`: notes go below the end marker.
//! Rejuvenate {3}{G}
//! Sorcery
//!
//! You gain 6 life.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread eb09660298ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rejuvenate
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 6)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
