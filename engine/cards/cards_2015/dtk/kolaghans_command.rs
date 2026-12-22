// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan's Command {1}{B}{R}
//! Instant
//!
//! Choose two —
//! • Return target creature card from your graveyard to your hand.
//! • Target player discards a card.
//! • Destroy target artifact.
//! • Kolaghan's Command deals 2 damage to any target.
// End of the generated card header.
// Phase draft 3a34df5bddb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KolaghansCommand
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::exactly(2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(&discard(target_player(), 1), &[TargetSpec::player()]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(&deal_damage_to_any_target(2), &[TargetSpec::any_target()]),
        ],
        spree: false,
    })])
    .card();
