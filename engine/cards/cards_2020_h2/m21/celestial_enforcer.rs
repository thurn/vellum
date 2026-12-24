// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Enforcer {2}{W}
//! Creature — Human Cleric, 2/3
//!
//! {1}{W}, {T}: Tap target creature. Activate only if you control a creature with flying.
// End of the generated card header.
// Provisional (unread 36743ec3acab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialEnforcer
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
