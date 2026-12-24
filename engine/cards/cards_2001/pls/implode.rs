// Generated from the card store by `just card header`: notes go below the end marker.
//! Implode {4}{R}
//! Sorcery
//!
//! Destroy target land.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 5a4c94e428e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Implode
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .card();
