// Generated from the card store by `just card header`: notes go below the end marker.
//! Funeral Charm {B}
//! Instant
//!
//! Choose one —
//! • Target player discards a card.
//! • Target creature gets +2/-1 until end of turn.
//! • Target creature gains swampwalk until end of turn. (It can't be blocked as long as defending
//! player controls a Swamp.)
// End of the generated card header.
// Phase draft 774cceb71679: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuneralCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&discard(target_player(), 1), &[TargetSpec::player()]),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, -1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::SWAMPWALK)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();
