// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Thoughts {4}{W}
//! Instant
//!
//! Exile target attacking creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 91dd8080391f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecondThoughts
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[exile(target()), draw(you(), 1)]))])
    .card();
