// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Certarch {U}
//! Creature — Vedalken Wizard, 1/1
//!
//! Metalcraft — {T}: Tap target artifact, creature, or land. Activate only if you control three or
//! more artifacts.
// End of the generated card header.
// Provisional (unread e95fc3b4d82b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenCertarch
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
