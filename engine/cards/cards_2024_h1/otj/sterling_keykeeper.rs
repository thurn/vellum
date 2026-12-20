// Generated from the card store by `just card header`: notes go below the end marker.
//! Sterling Keykeeper {1}{W}
//! Creature — Human Mercenary, 2/2
//!
//! {2}, {T}: Tap target non-Mount creature.
// End of the generated card header.
// Phase draft 451263838e33: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SterlingKeykeeper
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Mount)),
                ]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
