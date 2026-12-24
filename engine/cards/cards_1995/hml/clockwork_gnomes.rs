// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Gnomes {4}
//! Artifact Creature — Gnome, 2/2
//!
//! {3}, {T}: Regenerate target artifact creature.
// End of the generated card header.
// Provisional (unread 68459f8e8db5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClockworkGnomes
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&regenerate(target()))],
    )
    .card();
