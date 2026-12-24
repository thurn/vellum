// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Betrayal {B}
//! Instant
//!
//! Destroy target black creature.
// End of the generated card header.
// Provisional (unread 3523bdffa256, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkBetrayal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
