// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Gix {3}
//! Artifact
//!
//! Echo {3} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {1}, {T}: Tap target artifact, creature, or land.
// End of the generated card header.
// Phase draft c14ec65639a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfGix
    .abilities(&[
        Ability::echo(mana("{3}")),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
