// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Charm {R}
//! Instant
//!
//! Choose one —
//! • Destroy target Wall.
//! • Chaos Charm deals 1 damage to target creature.
//! • Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 6d8065ff47e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Wall),
            )],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
