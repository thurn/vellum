// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramblecrush {2}{G}{G}
//! Sorcery
//!
//! Destroy target noncreature permanent.
// End of the generated card header.
// Provisional (unread 4f35aa071b18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bramblecrush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&destroy(target()))])
    .card();
