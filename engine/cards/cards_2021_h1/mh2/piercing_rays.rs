// Generated from the card store by `just card header`: notes go below the end marker.
//! Piercing Rays {1}{W}
//! Sorcery
//!
//! Exile target tapped creature.
//! Forecast — {2}{W}, Reveal this card from your hand: Tap target untapped creature. (Activate this
//! ability only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPPED_CREATURE: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Tapped),
    ]),
);

pub static CARD: CardDef = Printed::PiercingRays
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&exile(target())),
        Ability::forecast(mana("{2}{W}"), &UNTAPPED_CREATURE, &Effect::Tap(target())),
    ])
    .card();
