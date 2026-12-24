// Generated from the card store by `just card header`: notes go below the end marker.
//! Dredge {B}
//! Instant
//!
//! Sacrifice a creature or land.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 7b4fdc2cef0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dredge
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(
            you(),
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            1,
        ),
        draw(you(), 1),
    ]))])
    .card();
