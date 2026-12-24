// Generated from the card store by `just card header`: notes go below the end marker.
//! Refocus {1}{U}
//! Instant
//!
//! Untap target creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread bcc9d0182809, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Refocus
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[Effect::Untap(target()), draw(you(), 1)]))])
    .card();
