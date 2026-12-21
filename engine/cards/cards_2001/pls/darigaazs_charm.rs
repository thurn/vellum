// Generated from the card store by `just card header`: notes go below the end marker.
//! Darigaaz's Charm {B}{R}{G}
//! Instant
//!
//! Choose one —
//! • Return target creature card from your graveyard to your hand.
//! • Darigaaz's Charm deals 3 damage to any target.
//! • Target creature gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft 6db9ab8ec722: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarigaazsCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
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
            Mode::new(&deal_damage_to_any_target(3), &[TargetSpec::any_target()]),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(3, 3)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();
