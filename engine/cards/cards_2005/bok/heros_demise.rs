// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero's Demise {1}{B}
//! Instant
//!
//! Destroy target legendary creature.
// End of the generated card header.
// Provisional (unread 4a584005e101, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerosDemise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
