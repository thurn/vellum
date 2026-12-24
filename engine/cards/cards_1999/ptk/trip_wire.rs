// Generated from the card store by `just card header`: notes go below the end marker.
//! Trip Wire {2}{G}
//! Sorcery
//!
//! Destroy target creature with horsemanship.
// End of the generated card header.
// Provisional (unread 177109ae47d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TripWire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::HORSEMANSHIP),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
