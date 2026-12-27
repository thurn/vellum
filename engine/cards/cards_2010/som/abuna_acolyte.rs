// Generated from the card store by `just card header`: notes go below the end marker.
//! Abuna Acolyte {1}{W}
//! Creature — Cat Cleric, 1/1
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! {T}: Prevent the next 2 damage that would be dealt to target artifact creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AbunaAcolyte
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&prevent_next_damage(Recipients::Permanents(target()), 2)),
    ])
    .card();
