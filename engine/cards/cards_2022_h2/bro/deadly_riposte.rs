// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Riposte {1}{W}
//! Instant
//!
//! Deadly Riposte deals 3 damage to target tapped creature and you gain 2 life.
// End of the generated card header.
// Provisional (unread fba6b1f16ce8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyRiposte
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            gain_life(you(), 2),
        ]))])
    .card();
