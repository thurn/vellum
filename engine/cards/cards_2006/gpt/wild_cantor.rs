// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Cantor {R/G}
//! Creature — Human Druid, 1/1
//!
//! ({R/G} can be paid with either {R} or {G}.)
//! Sacrifice this creature: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 5ecac4fa2d35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildCantor
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])
    .card();
