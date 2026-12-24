// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Pet {B}
//! Creature — Thrull, 1/1
//!
//! Sacrifice this creature: Add {B}.
// End of the generated card header.
// Provisional (unread 2750811a1190, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodPet
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::Black),
    )])
    .card();
