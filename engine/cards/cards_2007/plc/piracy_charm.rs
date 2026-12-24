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
// Provisional (unread d898857b6f70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiracyCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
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
    ]))])
    .card();
