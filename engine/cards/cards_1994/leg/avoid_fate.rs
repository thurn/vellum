// Generated from the card store by `just card header`: notes go below the end marker.
//! Avoid Fate {G}
//! Instant
//!
//! Counter target instant or Aura spell that targets a permanent you control.
// End of the generated card header.
// Provisional (unread edb818d87972, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvoidFate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Subtype(Subtype::Aura),
                ]),
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Whose(&Players::You),
                    }),
                    only: false,
                },
            ]),
        ))
        .effect(&counter(target()))])
    .card();
