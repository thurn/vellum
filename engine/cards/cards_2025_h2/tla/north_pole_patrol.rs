// Generated from the card store by `just card header`: notes go below the end marker.
//! North Pole Patrol {2}{U}
//! Creature — Human Soldier Ally, 2/3
//!
//! {T}: Untap another target permanent you control.
//! Waterbend {3}, {T}: Tap target creature an opponent controls. (While paying a waterbend cost,
//! you can tap your artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorthPolePatrol
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::of(
            ManaCost::generic(3),
            &[CostPart::waterbend(3), CostPart::TAP],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        ))
        .effect(&Effect::Tap(target())),
    ])
    .card();
