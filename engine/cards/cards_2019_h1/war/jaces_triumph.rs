// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Triumph {2}{U}
//! Sorcery
//!
//! Draw two cards. If you control a Jace planeswalker, draw three cards instead.
// End of the generated card header.
// Provisional (unread cc037b7adaca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesTriumph
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Subtype(Subtype::Jace),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &draw(you(), 3),
        &draw(you(), 2),
    ))])
    .card();
