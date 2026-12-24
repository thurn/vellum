// Generated from the card store by `just card header`: notes go below the end marker.
//! Haystack {1}{W}
//! Artifact
//!
//! {2}, {T}: Target creature you control phases out. (Treat it and anything attached to it as
//! though they don't exist until your next turn.)
// End of the generated card header.
// Provisional (unread c2dd69afd24f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Haystack
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&phase_out(target()))],
    )
    .card();
