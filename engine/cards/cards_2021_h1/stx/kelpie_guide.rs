// Generated from the card store by `just card header`: notes go below the end marker.
//! Kelpie Guide {2}{U}
//! Creature — Beast, 2/2
//!
//! {T}: Untap another target permanent you control.
//! {T}: Tap target permanent. Activate only if you control eight or more lands.
// End of the generated card header.
// Provisional (unread b17d75e1c54e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KelpieGuide
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Tap(target())),
    ])
    .card();
