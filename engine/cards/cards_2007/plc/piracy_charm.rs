// Generated from the card store by `just card header`: notes go below the end marker.
//! Piracy Charm {U}
//! Instant
//!
//! Choose one —
//! • Target creature gains islandwalk until end of turn. (It can't be blocked as long as defending
//! player controls an Island.)
//! • Target creature gets +2/-1 until end of turn.
//! • Target player discards a card.
// End of the generated card header.
// Phase draft 9ba08ac9518d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiracyCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::ISLANDWALK)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, -1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&discard(target_player(), 1), &[TargetSpec::player()]),
        ],
        spree: false,
    })])
    .card();
