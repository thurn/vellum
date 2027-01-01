// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Haze {W}
//! Instant — Arcane
//!
//! Prevent all damage that would be dealt by creatures this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherealHaze
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Permanents(permanents(creature())),
            prevention: Prevention::All,
            from: None,
            side: PreventSide::By,
            combat_only: false,
            then: None,
        })),
    ])
    .card();
