// Generated from the card store by `just card header`: notes go below the end marker.
//! Galestrike {2}{U}
//! Instant
//!
//! Return target tapped creature to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Phase draft 08da857aa497: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Galestrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
