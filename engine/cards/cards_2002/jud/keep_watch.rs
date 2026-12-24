// Generated from the card store by `just card header`: notes go below the end marker.
//! Keep Watch {2}{U}
//! Instant
//!
//! Draw a card for each attacking creature.
// End of the generated card header.
// Provisional (unread 12fa313dafb7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeepWatch
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
    })])
    .card();
