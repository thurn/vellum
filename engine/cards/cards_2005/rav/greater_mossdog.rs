// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Mossdog {3}{G}
//! Creature — Plant Dog, 3/3
//!
//! Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this
//! card from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread d6458c07446c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterMossdog
    .abilities(&[Ability::replacing(&Replacement::dredge(3))])
    .card();
