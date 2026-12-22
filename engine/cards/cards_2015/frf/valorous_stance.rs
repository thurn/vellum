// Generated from the card store by `just card header`: notes go below the end marker.
//! Valorous Stance {1}{W}
//! Instant
//!
//! Choose one —
//! • Target creature gains indestructible until end of turn. (Damage and effects that say "destroy"
//! don't destroy it.)
//! • Destroy target creature with toughness 4 or greater.
// End of the generated card header.
// Phase draft 36983393bb96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValorousStance
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
