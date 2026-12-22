// Generated from the card store by `just card header`: notes go below the end marker.
//! Illicit Shipment {3}{B}{B}
//! Sorcery
//!
//! Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When
//! you do, copy this spell.)
//! Search your library for a card, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 1041c6fb1148: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllicitShipment
    .abilities(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ItToHand))])
    .casting(&[CastingOption::Casualty(3)])
    .card();
