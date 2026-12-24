// Generated from the card store by `just card header`: notes go below the end marker.
//! Kill! Maim! Burn! {3}{B}{R}
//! Instant
//!
//! Choose one or more —
//! • Destroy target artifact.
//! • Destroy target creature.
//! • Kill! Maim! Burn! deals 3 damage to target player.
// End of the generated card header.
// Provisional (unread 55e222af7ef2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillMaimBurn
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 3),
        &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(&destroy(target()), &[TargetSpec::creature()]),
            Mode::new(&deal_damage_to(target_player(), 3), &[TargetSpec::player()]),
        ],
    ))])
    .card();
