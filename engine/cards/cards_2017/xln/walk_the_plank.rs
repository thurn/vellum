// Generated from the card store by `just card header`: notes go below the end marker.
//! Walk the Plank {B}{B}
//! Sorcery
//!
//! Destroy target non-Merfolk creature.
// End of the generated card header.
// Provisional (unread 7ee249401d4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkThePlank
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Merfolk)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
