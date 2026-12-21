// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Mossdog {3}{G}
//! Creature — Plant Dog, 3/3
//!
//! Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this
//! card from your graveyard to your hand.)
// End of the generated card header.
// Phase draft d6458c07446c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterMossdog
    .abilities(&[Ability::replacing(&Replacement::dredge(3))])
    .card();
