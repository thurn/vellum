// Generated from the card store by `just card header`: notes go below the end marker.
//! Illicit Shipment {3}{B}{B}
//! Sorcery
//!
//! Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When
//! you do, copy this spell.)
//! Search your library for a card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllicitShipment
    .abilities(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ItToHand))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Casualty(3)])
    .card();
