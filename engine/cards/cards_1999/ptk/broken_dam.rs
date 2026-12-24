// Generated from the card store by `just card header`: notes go below the end marker.
//! Broken Dam {U}
//! Sorcery
//!
//! Tap one or two target creatures without horsemanship.
// End of the generated card header.
// Provisional (unread 6539f2ff4891, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokenDam
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::HORSEMANSHIP)),
                ]),
            )
            .range(1, 2),
        )
        .effect(&Effect::Tap(target()))])
    .card();
