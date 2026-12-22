// Generated from the card store by `just card header`: notes go below the end marker.
//! Selenia, Dark Angel {3}{W}{B}
//! Legendary Creature — Phyrexian Angel, 3/3
//!
//! Flying
//! Pay 2 life: Return Selenia to its owner's hand.
// End of the generated card header.
// Phase draft 6e25658673c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeleniaDarkAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&return_to_hand(this()))
    ])
    .card();
