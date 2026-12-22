// Generated from the card store by `just card header`: notes go below the end marker.
//! Kill! Maim! Burn! {3}{B}{R}
//! Instant
//!
//! Choose one or more —
//! • Destroy target artifact.
//! • Destroy target creature.
//! • Kill! Maim! Burn! deals 3 damage to target player.
// End of the generated card header.
// Phase draft d8b4893e0ba6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillMaimBurn
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 3),
        repeat: false,
        extra: None,
        modes: &[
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
        spree: false,
    })])
    .card();
