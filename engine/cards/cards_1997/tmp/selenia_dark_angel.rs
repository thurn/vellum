// Generated from the card store by `just card header`: notes go below the end marker.
//! Selenia, Dark Angel {3}{W}{B}
//! Legendary Creature — Phyrexian Angel, 3/3
//!
//! Flying
//! Pay 2 life: Return Selenia to its owner's hand.
// End of the generated card header.
// Provisional (unread 6e25658673c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeleniaDarkAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&return_to_hand(this()))
    ])
    .card();
