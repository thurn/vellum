// Generated from the card store by `just card header`: notes go below the end marker.
//! Halt Order {2}{U}
//! Instant
//!
//! Counter target artifact spell.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 74b3a75bb0be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaltOrder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
